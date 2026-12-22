//! The month's line: a made good's price is the cost of the last way needed
//! (docs/designs/supply.md, piece 3; docs/rules/prices.md).
//!
//! At the start of every month, for every good a works or a hand can make,
//! each town's ways of getting it are lined up cheapest first:
//!
//! - **a works here,** up to what it can make this month, at a run's cost:
//!   its inputs delivered to its cell, its heat and its hours at the town's
//!   wage, carted to market, and the merchants' spread. Its plant is built, so
//!   it runs while the price covers the run;
//! - **brought** from a joined town's works, at that works' cost there with
//!   the handling and the freight;
//! - **made at home by hand** (`Hand`, matter's `data/matter/by_hand.toml`),
//!   at its hours, inputs and heat: no plant, no least size. Its hours are the
//!   household's own, those the market and the house leave its women,
//!   children and old (`who_works::home`), each at their pay: never more than
//!   the town has. Where the hand is asked for more, a home hour's price rises
//!   (`Line::home_price`) until the town's buyers ask no more than its hours
//!   can make. A hand's work is not carried; every town has its own hands;
//! - **the shelf:** what the merchants hold past a month's asking is sold
//!   first, and the makers are asked for the rest.
//!
//! Every town's buyers go to the cheapest way that still has some, all towns
//! together and in the order of what each way costs delivered: a way's load
//! goes to whichever town reaches it cheapest first, so a way is never counted
//! twice. A town's price is the delivered cost of the last way it needed.
//! Where the ways a town is reaching are enough before the next way's cost,
//! its households are read along their own choice (`wants::one_good`, the
//! worth of a shilling held) and the price is the one at which they want just
//! what the cheaper ways give. Where every way is full and no hand can make the
//! good, the last way needed is a works not yet built: the price is the
//! dearest way's cost and a unit's plant at the rate and its wear, or less
//! where the households want no more than is left below it; nothing comes of
//! that way this month, and the market's fill shares out what there is.
//!
//! The month is played once, in the order things happen (`sweep`): every
//! way is costed when the month opens, from what its maker reckons it pays;
//! the households choose once; each good is found once, the goods the
//! households buy first and then what their makers take, back to the raw, so
//! that a maker's asks for its inputs are known before an input's line is
//! found. Nothing is found twice: what a month's prices do to costs the next
//! month reads, and prices follow costs down a chain a stage a month, with
//! the merchants' shelves between.
//!
//! What it found is the month's: the works run at the share asked of them
//! (`Line::run`), the hands make what is asked of them (`Line::hand`), and
//! the merchants send what the line carried between towns (`Line::flows`). A
//! plan reads the price it would leave on the year's line (`Line::left`). The
//! line itself is kept in no save; the next month's starts from what it
//! leaves (`Was`), which is kept.
//!
//! **What the land grows is on the line too** (since 21 December 2026;
//! `land_goods`, `land::Slope`): the farm's grain, the pasture's wool, the
//! meadow's fodder, flax, hemp and cotton. Their ways are the land's own
//! month up its slope, a step for each small rise of the price, and loads
//! brought from another town's land or its shelf; the land hires at the price
//! the line finds, the same month. Two things are theirs alone. Where the
//! month's shelf is short, the town's households pay the price at which they
//! take only what it holds (`Line::shelf_price`, `kitchen`): a short shelf is
//! rationed by a price and not by the queue. That price is the kitchens'
//! alone: the town's price, which the works pay, the land hires on, a load
//! is bought at and the books read, stays the cost of the last way needed.
//! And nobody sells under what a kept load is worth, the land's price less
//! waiting and spoiling for the months a glut will last. What is felled, dug
//! or caught (wood, fish, stone, clay, coal, the ores) keeps the merchants'
//! rule: its prices move at the month's end, as before.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use isostate_globe::m;
use serde::Deserialize;

use crate::content::Content;
use crate::params::Params;
use crate::state::State;
use crate::wants::{Chose, Need};

mod land;
pub mod sweep;

/// What a month's line leaves the next (kept in a save, so that a game opened
/// plays the month it would have played): a month at home's price in each
/// town; what the month's other buyers asked, which reads no price of the
/// line's (the land's machines, the orders for plant, the railways and
/// canals, the lorries); the year's line, which a plan and the yearly review
/// read (`Line::cost_year` and the three beside it); and what each town's
/// works expect to get of each good of the land's (`land_share`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Was {
    /// (T)
    pub home_price: Vec<f64>,
    /// (T * G)
    pub fixed: Vec<f64>,
    /// (F)
    pub cost_year: Vec<f64>,
    /// (T * G)
    pub hand_year: Vec<f64>,
    /// (T * G)
    pub fixed_year: Vec<f64>,
    /// (T * G)
    pub sent_year: Vec<f64>,
    /// (T * G)
    pub land_expect: Vec<f64>,
}

/// The hours at home asked of a town are its own when they are within this
/// share of the hours it has: within it a month at home's price stands where
/// it is.
pub const HOME_HELD: f64 = 1e-3;

/// The most a month at home's price stands over its floor. Buyers who read
/// the price ask for less long before it; only asks fixed for the month
/// (plant on order, the land's machines) can hold it there, and then the
/// month cuts each good's making alike to the hours the town has
/// (`take_hands`). A bound, not a rule.
pub const HOME_REACH: f64 = 1e3;

/// A year in months: the year's line moves a twelfth of the way to each
/// month's (`find`), so that what a plan and the yearly review read is the
/// last twelve months' and not the last one's.
const YEAR: f64 = 12.0;

// ---------------------------------------------------------------- the hand's ways

/// A good made at home by hand (matter's `data/matter/by_hand.toml`): a load
/// of it from the year a hand could first make it, in hours, the goods it
/// buys and the heat it burns. No plant and no least size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hand {
    pub year: i64,
    /// worker-months a load
    pub labor: f64,
    /// the goods a load takes, bought
    pub inputs: Vec<(usize, f64)>,
    /// heat a load, in the core's units, at a hearth
    pub heat: f64,
}

#[derive(Deserialize)]
struct HandFile {
    #[serde(default)]
    hand: Vec<HandRow>,
}

#[derive(Deserialize)]
struct HandRow {
    good: String,
    year: i64,
    labor: f64,
    #[serde(default)]
    inputs: BTreeMap<String, f64>,
    #[serde(default)]
    heat: f64,
}

/// The hand's ways of `text` laid on the content's goods, by name; a row whose
/// good or any of whose goods the content lacks is left out. How many were laid.
pub fn lay_hands(C: &mut Content, text: &str) -> Result<usize, String> {
    let file: HandFile = toml::from_str(text).map_err(|e| format!("by_hand.toml: {e}"))?;
    C.hand = vec![None; C.G];
    let mut laid = 0;
    'rows: for r in file.hand {
        let Some(&g) = C.good_index.get(&r.good) else { continue };
        if !(r.labor >= 0.0 && r.labor.is_finite() && r.heat >= 0.0 && r.heat.is_finite()) {
            return Err(format!("by_hand.toml: {}: hours and heat must be numbers of nought or more", r.good));
        }
        let mut inputs = Vec::new();
        for (name, q) in &r.inputs {
            let Some(&k) = C.good_index.get(name) else { continue 'rows };
            if !(*q >= 0.0 && q.is_finite()) {
                return Err(format!("by_hand.toml: {}: {name} must be a number of nought or more", r.good));
            }
            if *q > 0.0 {
                inputs.push((k, *q));
            }
        }
        inputs.sort_by_key(|x| x.0);
        C.hand[g] = Some(Hand { year: r.year, labor: r.labor, inputs, heat: r.heat });
        laid += 1;
    }
    Ok(laid)
}

/// Good `g`'s hand's way, where the content has one.
pub fn hand_of(C: &Content, g: usize) -> Option<&Hand> {
    C.hand.get(g).and_then(|h| h.as_ref())
}

/// Whether a hand can make good `g` in `year`: its hand's way's year has come
/// and the good is in the game (`Content::good_begun`).
pub fn hand_can(C: &Content, st: &State, g: usize, year: i64) -> bool {
    hand_of(C, g).is_some_and(|h| year >= h.year) && C.good_begun(g, year, &st.tech_year)
}

/// The year whose months are running, as the hand's ways read it: the
/// warm-up's months run with none (`EngelState::year_now`), and settle the
/// world of the first year.
pub fn year_of(st: &State, C: &Content) -> i64 {
    if st.engel.year_now > 0 { st.engel.year_now } else { C.start_year }
}

/// The goods the line prices: those a method or a hand makes and no land use
/// gives. The land's goods keep their own rule until the land's season.
pub fn made_goods(C: &Content) -> Vec<bool> {
    let mut made = vec![false; C.G];
    for m in 0..C.M {
        for &(g, y) in &C.method_outputs[m] {
            if y > 0.0 {
                made[g] = true;
            }
        }
    }
    for (g, x) in made.iter_mut().enumerate() {
        *x |= hand_of(C, g).is_some();
    }
    for outs in &C.sector_outputs {
        for &(g, _) in outs {
            made[g] = false;
        }
    }
    // and what the land grows, whose ways are the land's month up its slope
    for (x, &land) in made.iter_mut().zip(&land_goods(C)) {
        *x |= land;
    }
    made
}

/// The goods of the land's that the line prices (docs/rules/prices.md, "The
/// land's goods on the line"): what the land grows. Every good of a land use
/// that tills its ground or grazes it: the farm's grain, the pasture's wool,
/// the meadow's fodder, flax, hemp and cotton. These uses bid
/// for the same squares, so they are priced by one rule or the land is bid
/// for by one quick price against slow ones. What is dug or felled draws down
/// a stock in the ground or on it, and keeps the merchants' rule until the
/// land's season (supply.md, piece 4).
pub fn land_goods(C: &Content) -> Vec<bool> {
    let mut land = vec![false; C.G];
    for (s, outs) in C.sector_outputs.iter().enumerate() {
        if (C.tilled(s) || C.grazed(s)) && !crate::mines::is_extractive(C, s) {
            for &(g, y) in outs {
                if y > 0.0 && g < C.G {
                    land[g] = true;
                }
            }
        }
    }
    land
}

/// The made goods in the order their costs pass: a good after the goods its
/// makers buy, as far as no ring makes that impossible (a ring's goods keep
/// the goods' order among themselves).
fn upstream_first(C: &Content, made: &[bool]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let G = C.G;
    let mut inputs: Vec<Vec<usize>> = vec![Vec::new(); G];
    // (a good's fuels are among its inputs where its making burns heat)
    let fuels: Vec<usize> = C.fuel_goods.iter().copied().filter(|&k| made[k]).collect();
    for m in 0..C.M {
        for &(g, y) in &C.method_outputs[m] {
            if y > 0.0 && made[g] {
                for k in (0..G).filter(|&k| C.m_in[(m, k)] > 0.0 && made[k] && k != g) {
                    inputs[g].push(k);
                }
                if C.m_heat[m] > 0.0 {
                    inputs[g].extend(fuels.iter().copied().filter(|&k| k != g));
                }
            }
        }
    }
    for (g, list) in inputs.iter_mut().enumerate() {
        if let Some(h) = hand_of(C, g) {
            list.extend(h.inputs.iter().map(|x| x.0).filter(|&k| made[k] && k != g));
            if h.heat > 0.0 {
                list.extend(fuels.iter().copied().filter(|&k| k != g));
            }
        }
        list.sort_unstable();
        list.dedup();
    }
    let mut depth = vec![0usize; G];
    for _ in 0..G.min(64) {
        let mut moved = false;
        for g in (0..G).filter(|&g| made[g]) {
            let d = 1 + inputs[g].iter().map(|&k| depth[k]).max().unwrap_or(0);
            let d = d.min(G);
            if d != depth[g] {
                depth[g] = d;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let mut order: Vec<usize> = (0..G).filter(|&g| made[g]).collect();
    order.sort_by_key(|&g| (depth[g], g));
    (order, inputs)
}

// ---------------------------------------------------------------- the ways

/// Where a way on the line comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// a works standing (a counted record is one way, all its shops)
    Works(usize),
    /// the town's hands at home
    Hand,
    /// capacity on order at a works, read by plans only
    Order(usize),
    /// a plan read on the line
    Plan,
    /// the town's land, a step up its slope (`land::Slope`)
    Land,
    /// what the town's shelf holds of a good the land grows past its own next
    /// month's asking, for another town to fetch at what a kept load is worth
    Shelf,
}

/// One way of getting a good: its town, what a unit costs at that town's
/// market, and what it can give in a month (infinite for the hand).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub from: From,
    pub town: usize,
    pub cost: f64,
    pub cap: f64,
}

/// A works' run as the line costs it: a unit of capacity's goods, heat and
/// hours (its recipe at its shops' size and productivity, its hands walking
/// to its cell, its machines as they held last month), its one good and that
/// good's yield, and its carting a unit of output to market.
#[derive(Clone, Debug)]
struct Run {
    f: usize,
    town: usize,
    cell: usize,
    good: usize,
    yld: f64,
    /// what it can make this month: its capacity at its inputs' fill, as far as the
    /// hands it had and those that come to it this month at the hiring's pace can work
    cap: f64,
    /// its hands of last month, and its inputs' fill
    had: f64,
    fill: f64,
    inputs: Vec<(usize, f64)>,
    heat: f64,
    hours: f64,
    cart: f64,
}

/// Works `f`'s run as the line costs it, at shops of capacity `K` (its own
/// where it stands, what it has on order where nothing stands yet): None
/// where it makes no good the line prices.
fn run_of(st: &State, C: &Content, P: &Params, made: &[bool], land: &[bool], f: usize, K: f64) -> Option<Run> {
    let care = crate::care::method(C);
    let (t, m) = (st.f_town[f], st.method(f));
    if !st.town_active.get(t).copied().unwrap_or(false) {
        return None;
    }
    let &(g, yld) = C.method_outputs[m].first()?;
    if !(yld > 0.0) || !made[g] {
        return None;
    }
    let (fac, heat, l0) = crate::econ::unit_factors(C, care, m, K, st.f_prod[f]);
    if !(fac.is_finite() && heat.is_finite() && l0.is_finite()) {
        return None;
    }
    let cell = st.f_cell[f];
    let mut l = [l0];
    crate::works::walk_to_work(st, P, &[cell], &mut l);
    let base = l[0];
    let mut hours = base;
    let mut inputs: Vec<(usize, f64)> = (0..C.G).filter(|&k| C.m_in[(m, k)] != 0.0).map(|k| (k, C.m_in[(m, k)] * fac)).collect();
    let held = st.tasks.f_held.get(f).filter(|h| h.iter().any(|&x| x > 0.0));
    if let Some(a) = held.and_then(|h| crate::tasks::adjust(st, C, P, t, m, h)) {
        hours = base * a.factor;
        for &(k, v) in &a.run {
            match inputs.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += base * v,
                None => inputs.push((k, base * v)),
            }
        }
    }
    // (the line asks a works' made inputs of their own lines: a works expects of each good
    // the land gives the share the town got of it last month, and of the rest all it asks;
    // what the month's market gives it then limits what it makes. What the land grows is on
    // the line since 21 December 2026 and a works still expects of it what the town got: its
    // price climbs by a month's keeping, and a shortage can last. Which goods the land
    // grows is read from the content (`land`), never from last month's line: a save keeps
    // no line, and a game opened from one must play as the game that wrote it)
    let fill = inputs.iter().filter(|&&(k, q)| q > 0.0 && (!made[k] || land.get(k).copied().unwrap_or(false))).map(|&(k, _)| land_share(st, t, k)).fold(1.0f64, f64::min);
    let cart = crate::carriage::freight_at(st, P, t) * C.weight[g] * st.dcatch[cell];
    // (a works' hands come to it at the hiring's pace, `labor_adjust_firm` of the gap a
    // month, and it works up what they can: econ's `firm_demand` and `q_des`)
    let had = st.f_labor.get(f).copied().unwrap_or(0.0).max(0.0);
    let K = st.f_K[f];
    let cap = if hours > 0.0 && fill > 0.0 {
        let kf = P.labor_adjust_firm;
        crate::caps!(LineHands, m, had, K, ((had + kf * (K * hours * fill - had)) / (hours * fill)).clamp(0.0, K));
        ((had + kf * (K * hours * fill - had)) / (hours * fill)).clamp(0.0, K) * yld * fill
    } else {
        K * yld * fill
    };
    Some(Run { f, town: t, cell, good: g, yld, cap, had, fill, inputs, heat, hours, cart: if cart.is_finite() { cart } else { 0.0 } })
}

/// How much of a month's news of a good of the land's a town's works take in:
/// the weight a works' own "supplied" gives its last month (`econ.rs`, `f_fill`).
const LAND_LEARN: f64 = 0.3;

/// The share of what they ask of good `k` of the land's that town `t`'s works
/// expect to get: what the town has lately got of what it asked
/// (`learn_land`). Last month alone flips: works that got no ore stand off the
/// line the next month and ask none, and a month in which nothing was asked
/// reads as all of it got (iron ore at Carstrand, planet 2's half start, 1800:
/// forty-three works on the line and off it by turns).
pub fn land_share(st: &State, t: usize, k: usize) -> f64 {
    if let Some(&e) = st.line_was.land_expect.get(t * st.price.cols + k) {
        if e.is_finite() {
            return e.clamp(0.0, 1.0);
        }
    }
    if st.fill.rows > t && st.fill.cols > k { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 }
}

/// What town `t`'s burners count on of each fuel, in `C.fuel_goods`' order: the
/// share of what the town asked of it that the town has lately got, the same
/// expectation a works has of a good of the land's (`land_share`). A made
/// fuel's price can be the cost of a works not yet built, and then it does not
/// say that none of the fuel comes; a burner's mix counts a fuel by this
/// (`econ::heat_mix_had`; docs/rules/prices.md, "A burner burns what is to be
/// had"). It reads what a save keeps and nothing else (`Was::land_expect`, and
/// before the first line the month's fill, which opens at all of every good), so
/// that a game opened from a save burns as the game that wrote it.
pub fn fuels_had(st: &State, C: &Content, t: usize) -> Vec<f64> {
    C.fuel_goods.iter().map(|&k| land_share(st, t, k)).collect()
}

/// The least of `land_share` over the goods of the land's a run of method `m`
/// takes in town `t`: what a plan expects its plant to work at for want of them.
/// The goods are told from the content alone (what a land use gives, and what
/// no method and no hand makes), never from last month's line: a save keeps no
/// line, and a game opened from one must plan as the game that wrote it.
pub fn land_share_of(st: &State, C: &Content, t: usize, m: usize) -> f64 {
    let of_the_land = |k: usize| {
        C.sector_outputs.iter().any(|outs| outs.iter().any(|&(g, _)| g == k)) || !(C.method_outputs.iter().any(|outs| outs.iter().any(|&(g, y)| g == k && y > 0.0)) || hand_of(C, k).is_some())
    };
    (0..C.G).filter(|&k| C.m_in[(m, k)] > 0.0 && of_the_land(k)).map(|k| land_share(st, t, k)).fold(1.0f64, f64::min)
}

/// What each town's works expect of each good at the start of a month
/// (`Was::land_expect`): three tenths of the way from what they expected to
/// the share the town got last month of what it asked; a month in which
/// nothing was asked teaches nothing, unless the good stands on the merchants'
/// shelf, which a town takes as to be had.
fn learn_land(st: &State) -> Vec<f64> {
    let (T, G) = (st.price.rows, st.price.cols);
    let was = &st.line_was.land_expect;
    let crumb = crate::prices::UNIT_CRUMB;
    (0..T * G)
        .map(|i| {
            let (t, k) = (i / G, i % G);
            let got = if st.fill.rows > t && st.fill.cols > k { st.fill[(t, k)].clamp(0.0, 1.0) } else { 1.0 };
            let asked = if st.requests.rows > t && st.requests.cols > k { st.requests[(t, k)] } else { 0.0 };
            let shelf = if st.inv.rows > t && st.inv.cols > k { st.inv[(t, k)] } else { 0.0 };
            match was.get(i).copied().filter(|e| e.is_finite()) {
                None => got,
                Some(e) if asked > crumb => {
                    crate::caps!(LandLearn, k, 1.0, got, e + LAND_LEARN * (got - e));
                    e + LAND_LEARN * (got - e)
                }
                Some(e) if shelf > crumb => e + LAND_LEARN * (1.0 - e),
                Some(e) => e,
            }
        })
        .collect()
}

/// The runs of the works standing that make a good the line prices.
fn runs(st: &State, C: &Content, P: &Params, made: &[bool], land: &[bool]) -> Vec<Run> {
    (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_K[f] > 1e-9).filter_map(|f| run_of(st, C, P, made, land, f, st.shop_K(f))).collect()
}

/// A run's cost a unit of its good at its town's market, at the prices `p`
/// (T * G) and the town's wage: its inputs delivered to its cell, its heat
/// there, its hours, its carting to market and the merchants' spread. None
/// where any of it has no price.
fn unit_cost(st: &State, C: &Content, P: &Params, run: &Run, p: &[f64], priced: &dyn Fn(usize, usize) -> bool, spread: f64) -> Option<f64> {
    let (t, G) = (run.town, C.G);
    let mut cost = run.hours * st.wage[t];
    for &(k, q) in &run.inputs {
        if !priced(t, k) {
            return None;
        }
        let pt = p[t * G + k];
        cost += q * (pt + st.delta[(k, run.cell)]).max(0.25 * pt);
    }
    if run.heat > 0.0 {
        cost += run.heat * heat_unit(st, C, P, t, Some(run.cell), p, priced);
    }
    let unit = (cost / run.yld + run.cart) / (1.0 - spread);
    (unit.is_finite() && unit > 0.0).then_some(unit)
}

// ---------------------------------------------------------------- the buyers

/// The households of one town as the month will meet them: each group's
/// heads, money for goods, what it holds at hand, and the town's weights.
#[derive(Clone, Debug, Default)]
pub struct Town {
    pub heads: [f64; 2],
    pub money: [f64; 2],
    pub held: [Vec<f64>; 2],
    pub weights: Vec<f64>,
}

/// What the households of every town are, and the needs and the goods that
/// serve them, for the line to read their choice.
#[derive(Clone, Debug, Default)]
pub struct Households {
    pub towns: Vec<Town>,
    pub needs: Vec<Need>,
    pub servers: Vec<Vec<(usize, f64)>>,
}

/// One town's households at the line's prices: what each group chose there.
#[derive(Clone, Debug)]
struct Chosen {
    ch: [Chose; 2],
}

impl Households {
    /// What a town's households buy of good `g` at `x`, every other good at
    /// `row`, the worth of a shilling held at what they chose at `row`.
    fn one(&self, t: usize, c: &Chosen, of_g: &[usize], row: &[f64], g: usize, x: f64) -> f64 {
        if of_g.is_empty() {
            return 0.0;
        }
        let tw = &self.towns[t];
        let mut q = 0.0;
        for k in 0..2 {
            let (heads, money) = (tw.heads[k], tw.money[k].max(0.0));
            if heads > 0.0 && money > 0.0 {
                q += heads * crate::wants::one_good(c.ch[k], money / heads, &self.needs, &tw.weights, &tw.held[k], &self.servers, of_g, row, g, x);
            }
        }
        q
    }

    /// What a town's households take of good `g` at `x` where some of the
    /// other goods they chose are not to be had: what they ask of it by their
    /// choice (`one`), and what they will seek of it at the market when a good
    /// they chose for the same need is not on the shelf, as the market's second
    /// round gives it them (`wants::clear_town`: a ration not had of one food
    /// is sought of the cheapest still there, a unit of the need for a unit, as
    /// far as the money meant for it goes), and never more than their money for
    /// goods buys at `x`. `short(k)` is the share of what the town asks of good
    /// `k` that it does not get; `row_x` is the caller's, to hold the town's
    /// prices with `g` at `x`.
    #[allow(clippy::too_many_arguments)]
    fn one_sought(&self, t: usize, c: &Chosen, of_g: &[usize], row: &[f64], g: usize, x: f64, short: &dyn Fn(usize) -> f64, row_x: &mut Vec<f64>) -> f64 {
        let mut q = self.one(t, c, of_g, row, g, x);
        if !(x > 0.0) || !x.is_finite() {
            return q;
        }
        row_x.clear();
        row_x.extend_from_slice(row);
        row_x[g] = x;
        for &s in of_g {
            let Some(&(_, prop_g)) = self.servers[s].iter().find(|v| v.0 == g) else { continue };
            if !(prop_g > 0.0) {
                continue;
            }
            let unit_g = x / prop_g;
            // (it is sought of the cheapest a unit of the need of those still on the
            // shelf: a good the town gets all it asks of is still there, one it comes
            // short of is not)
            if self.servers[s].iter().any(|&(j, prop)| j != g && prop > 0.0 && short(j) < SHORT_NONE && row[j] / prop < unit_g) {
                continue;
            }
            for &(k, prop) in &self.servers[s] {
                let lack = short(k);
                if k == g || !(prop > 0.0) || !(lack > 0.0) || !row[k].is_finite() {
                    continue;
                }
                let asked = self.one(t, c, &[s], row_x, k, row[k]);
                if asked > 0.0 {
                    let by_money = ((row[k] / prop) / unit_g).min(1.0);
                    q += lack * asked * prop / prop_g * by_money;
                }
            }
        }
        // (and nobody buys more of a good than all their money for goods buys of it:
        // the worth of a shilling is held along the price, a purse is not)
        let purse: f64 = self.towns[t].money.iter().map(|x| x.max(0.0)).sum();
        q.min(purse / x)
    }

    /// Each group's choice at the prices `row` (infinite where none).
    fn choose(&self, t: usize, row: &[f64]) -> Chosen {
        let tw = &self.towns[t];
        let S = self.needs.len();
        let shop = crate::wants::Shop::at(row, &self.servers, &self.needs);
        let (mut low, mut more) = (vec![0.0; S], vec![0.0; S]);
        let mut ch = [Chose::NONE; 2];
        for k in 0..2 {
            let (heads, money) = (tw.heads[k], tw.money[k].max(0.0));
            if heads > 0.0 && money > 0.0 {
                ch[k] = crate::wants::choose_lam(money / heads, &self.needs, &tw.weights, &shop, &tw.held[k], &mut low, &mut more);
            }
        }
        Chosen { ch }
    }
}

/// Under this share of its asking not got, a good is on the shelf for whoever
/// seeks it (`Households::one_sought`): a reading's tolerance, a twentieth.
const SHORT_NONE: f64 = 0.05;

/// What a town's buyers ask of one good at a price: the asks that do not read
/// the price (`fixed`: the land's, the orders for plant and the ways' as they
/// asked last month, and the works' and the hands' for what the month's line
/// has asked them to make) and the households' along their choice, less what
/// the merchants' shelf holds past a month of it, as far as it keeps (`keep`).
#[derive(Clone, Copy, Debug)]
struct Ask {
    fixed: f64,
    stock: f64,
    keep: f64,
}

impl Ask {
    /// What the makers must give at a month's asking `d`: what next month's
    /// buyers will want, less the stock that will be left of this month's.
    fn need(&self, d: f64) -> f64 {
        (d - (self.stock - d).max(0.0) * self.keep).max(0.0)
    }
}

// ---------------------------------------------------------------- the month's line

/// What the month's line found.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub on: bool,
    pub towns: usize,
    pub goods: usize,
    /// (G): the goods it priced
    pub made: Vec<bool>,
    /// (F): the share of its capacity at its fill each works is asked to run
    pub run: Vec<f64>,
    /// (F): the share of its capacity each works is asked to make, at the fill
    /// it expects of the goods the land gives it (`fill`)
    pub give: Vec<f64>,
    pub fill: Vec<f64>,
    /// (T * G): what each town's hands are asked to make
    pub hand: Vec<f64>,
    /// (T * G): a unit by hand at the town's market (NaN: no hand can)
    pub hand_cost: Vec<f64>,
    /// what the line carried between towns: (from, to, good, load)
    pub flows: Vec<(usize, usize, usize, f64)>,
    /// (T * G): the line's price (NaN: none here)
    pub price: Vec<f64>,
    /// (T * G): what the makers were asked for at the price
    pub need: Vec<f64>,
    /// (T * G): which way set the price: 0 none, 1 a works, 2 brought, 3 the
    /// hand, 4 the buyers between two ways, 5 a works to be built, 6 the shelf,
    /// 7 the town's land
    pub set_by: Vec<u8>,
    /// (T * G): for a good of the land's, the price at which the month's
    /// buyers take only what the shelf holds, where that is over `price` (NaN
    /// elsewhere): what they pay this month, and the land is paid
    pub shelf_price: Vec<f64>,
    /// (T * G): for a good of the land's, the cost of the dearest step of the
    /// town's own land that any town took (NaN where none was taken): the
    /// price its land hires at, and the least the good sells at there. A town
    /// whose land feeds a dearer town pays what the dearer town's carters pay
    /// for the load.
    pub land_call: Vec<f64>,
    /// (T * G): what the line reckoned the town's land would bring of the
    /// good this month, for itself and for the towns it sends to
    pub land_reck: Vec<f64>,
    /// (T * G): for a good of the land's, the dearest step laid for the town's
    /// own land where a kept load's worth ended its steps (`land::Slope::steps`,
    /// the reach); infinite where the land itself ended them, NaN where none
    /// were laid
    pub land_reach: Vec<f64>,
    /// (T * G): the month's buyers took all of that dearest step: the land's
    /// price would have stood higher this month but for the reach
    pub land_bound: Vec<bool>,
    /// (G): the goods the land grows that the line prices (`land_goods`)
    pub land: Vec<bool>,
    /// (T * G): what the line sent to other towns from the town's shelf
    /// (`From::Shelf`), of what it sent in all (`sent`)
    pub shelf_sent: Vec<f64>,
    /// what a load kept a month is worth of next month's price, less what
    /// spoils: a month's interest at the rate taken off
    pub shelf: f64,
    /// (G): every way of the good, each town's, as the line costed it; what
    /// each gave, all towns together; and every load it gave a town: (way,
    /// town, load, delivered cost)
    pub ways: Vec<Vec<Way>>,
    pub gives: Vec<Vec<f64>>,
    pub takes: Vec<Vec<(usize, usize, f64, f64)>>,
    /// Where the line is checked (`set_check`): what it found against itself
    pub held: Option<Held>,
    /// (T * G): what came into each town from other towns, each load at its delivered cost
    pub brought: Vec<Vec<(f64, f64)>>,
    /// (T * G): what each town's ways sent away
    pub sent: Vec<f64>,
    /// (T * G): the asks that do not read the price, the stock and its keep
    asks: Vec<Ask>,
    /// (T * G): a unit from a works not yet built (`next_works`; NaN: none known)
    next: Vec<f64>,
    /// per town: the households, and what each group chose at the line's prices
    hh: Households,
    chosen: Vec<Option<Chosen>>,
    /// (G): the needs each good serves
    serving: Vec<Vec<usize>>,
    /// (T * G): the prices the households chose at (infinite where none)
    offered: Vec<f64>,
    /// the capacity on order: (town, good, cost a unit, load a month), the works'
    /// orders as the month found them and the plans taken since (`Line::order`)
    pending: Vec<(usize, usize, f64, f64)>,
    /// the same by town and good
    pending_at: BTreeMap<(usize, usize), Vec<(f64, f64)>>,
    /// each town's line of a good walked down with no plan on it (`walk`), kept
    /// from the first plan that reads it until an order is added there
    walks: Walks,
    /// (F): where each works' way stands among its good's (`ways`; none: `u32::MAX`)
    way_of: Vec<u32>,
    /// (F): what each works' plant can give a month with all its hands come
    /// (its capacity, its yield and its fill): what a plan reads of it
    /// (`plan_cap`), where the month's line has only what the hands it has and
    /// those the hiring's pace brings can work up
    pub plant: Vec<f64>,
    /// The year's line, which a plan and the yearly review read (`plan_ways`,
    /// `plan_need`, `needed`): each works' unit cost at its town's market (F),
    /// a unit by hand (T * G), the asks that do not read the price (T * G) and
    /// what each town's ways sent away (T * G), each a mean over a year: a
    /// twelfth of the way from last month's mean to the month's. A save keeps
    /// them (`Was`).
    pub cost_year: Vec<f64>,
    pub hand_year: Vec<f64>,
    pub fixed_year: Vec<f64>,
    pub sent_year: Vec<f64>,
    /// (F): the wage at which each works' run would just pay at what its good
    /// fetches where the line sold it: its town's wage and what its unit costs
    /// under the price, in its hours (infinite: the line costed no run of it,
    /// or its run takes no hours)
    pub bid: Vec<f64>,
    /// (T): the hours at home each town has this month, in working months
    /// (`who_works::home`); the least a working month at home is paid (its
    /// people's pay over a man's, at the town's wage); the price of a month
    /// at home the line found; and the months it asked of each town's hands
    pub home: Vec<f64>,
    pub home_floor: Vec<f64>,
    pub home_price: Vec<f64>,
    pub home_asked: Vec<f64>,
}

/// A town's line of one good as a plan reads it (`Line::left`): the town's
/// ways (its own, what came in, what is on order), cheapest first, walked down
/// with no plan among them. `before[i]` is what the buyers had been served,
/// the cost of the last way taken (NaN: none) and what they asked there when
/// the walk came to way `i`; `need[i]` what they ask at way `i`'s cost (NaN
/// where the walk did not read it); `end` the way at which the walk ended and
/// `price` the price there (every way full: the ways' count, and NaN).
#[derive(Clone, Debug, Default)]
struct Walk {
    ways: Vec<(f64, f64)>,
    before: Vec<(f64, f64, f64)>,
    need: Vec<f64>,
    end: usize,
    price: f64,
}

/// The walks kept (`Line::walks`). A copy of a line starts with none.
#[derive(Debug, Default)]
struct Walks(std::sync::Mutex<BTreeMap<(usize, usize), std::sync::Arc<Walk>>>);

impl Clone for Walks {
    fn clone(&self) -> Walks {
        Walks::default()
    }
}

/// What the line asks works `f` to make this month, as a share of its
/// capacity, and the fill it expects of the goods the land gives it.
pub fn give_share(st: &State, f: usize) -> (f64, f64) {
    if !st.line.on {
        return (1.0, st.f_fill.get(f).copied().unwrap_or(1.0));
    }
    (st.line.give.get(f).copied().unwrap_or(0.0), st.line.fill.get(f).copied().unwrap_or(1.0))
}

/// The wage at which works `f`'s run just pays at the month's prices
/// (`Line::bid`): infinite where the line gives none.
pub fn bid_wage(st: &State, f: usize) -> f64 {
    if !st.line.on {
        return f64::INFINITY;
    }
    st.line.bid.get(f).copied().unwrap_or(f64::INFINITY)
}

pub fn run_share(st: &State, f: usize) -> f64 {
    if !st.line.on {
        return 1.0;
    }
    st.line.run.get(f).copied().unwrap_or(0.0)
}

/// The hands at home this month: what each town's hands make of each good
/// (T * G), and the worker-months it takes in each town.
#[derive(Clone, Debug, Default)]
pub struct AtHome {
    pub q: Vec<f64>,
    pub hours: Vec<f64>,
    /// (T * G): the goods the making takes, and (T * G) the fuel for its heat
    pub asks: crate::mat::Mat,
    pub fuel: crate::mat::Mat,
}

/// The hands the line asked to make at home: as many working months of the
/// town's hours at home as it asked (`Line::home_asked`), never more than the
/// town has (where the line did not settle, each good's making cut alike).
/// What they make, and the goods and fuel they ask of the market for it at the
/// month's prices. Their hours are the household's own: nobody is taken from
/// the hands for hire.
pub fn take_hands(st: &State, C: &Content, P: &Params) -> AtHome {
    let (T, G) = (st.line.towns, C.G);
    let mut out = AtHome { q: vec![0.0; T * G], hours: vec![0.0; T], asks: crate::mat::Mat::zeros(T, G), fuel: crate::mat::Mat::zeros(T, G) };
    if !st.line.on || st.line.hand.len() != T * G || st.line.goods != G || st.line.home.len() != T {
        return out;
    }
    let fuels = &C.fuel_goods;
    let heat_f: Vec<f64> = fuels.iter().map(|&g| C.heat[g]).collect();
    let mut share = vec![0.0; fuels.len()];
    for t in 0..T {
        let mut hours = 0.0;
        for g in 0..G {
            let q = st.line.hand[t * G + g];
            if q > 0.0 {
                if let Some(h) = hand_of(C, g) {
                    hours += q * h.labor;
                }
            }
        }
        if !(hours > 0.0) {
            continue;
        }
        let has = st.line.home[t].max(0.0);
        let cut = if hours > has { has / hours } else { 1.0 };
        crate::caps!(HomeHours, t, has, hours, hours.min(has));
        out.hours[t] = hours * cut;
        // the fuels' mix at the town's prices, as the line costed the heat
        let fp: Vec<f64> = fuels.iter().map(|&k| if crate::prices::has_price(st, t, k) { st.price[(t, k)] } else { f64::INFINITY }).collect();
        let burns = fp.iter().any(|p| p.is_finite());
        if burns {
            crate::econ::heat_mix_had(&fp, &heat_f, P.heat_theta, &fuels_had(st, C, t), &mut share);
        }
        for g in 0..G {
            let q = st.line.hand[t * G + g] * cut;
            let Some(h) = hand_of(C, g) else { continue };
            if !(q > 0.0) {
                continue;
            }
            out.q[t * G + g] = q;
            for &(k, x) in &h.inputs {
                out.asks[(t, k)] += q * x;
            }
            if h.heat > 0.0 && burns {
                for (j, &k) in fuels.iter().enumerate() {
                    let v = q * h.heat * share[j] / heat_f[j];
                    out.asks[(t, k)] += v;
                    out.fuel[(t, k)] += v;
                }
            }
        }
    }
    out
}

/// What the hands made of their making (`take_hands`), given the market's
/// fill of each good in each town (`fill`, T by G): each good's making goes as
/// far as the scarcest of its goods and its heat allows. The goods they used
/// (T by G) and what they made (T * G).
pub fn made_at_home(C: &Content, home: &AtHome, fill: &crate::mat::Mat) -> (crate::mat::Mat, crate::mat::Mat, Vec<f64>) {
    let G = C.G;
    let T = home.hours.len();
    let mut used = crate::mat::Mat::zeros(T, G);
    let mut fuel = crate::mat::Mat::zeros(T, G);
    let mut made = vec![0.0; T * G];
    for t in 0..T {
        if !(home.hours[t] > 0.0) {
            continue;
        }
        let ha = heat_asked(C, home, t);
        for g in 0..G {
            let q = home.q[t * G + g];
            let Some(h) = hand_of(C, g) else { continue };
            if !(q > 0.0) {
                continue;
            }
            let mut phi = 1.0f64;
            for &(k, _) in &h.inputs {
                phi = phi.min(fill[(t, k)]);
            }
            if h.heat > 0.0 {
                // (the fuel it asked, at each fuel's fill, against the heat it asked)
                let (mut asked, mut got) = (0.0, 0.0);
                for &k in &C.fuel_goods {
                    let share = if home.fuel[(t, k)] > 0.0 { home.fuel[(t, k)] } else { 0.0 };
                    asked += share * C.heat[k];
                    got += share * C.heat[k] * fill[(t, k)];
                }
                if asked > 0.0 {
                    phi = phi.min(got / asked);
                } else {
                    phi = 0.0;
                }
            }
            let phi = phi.clamp(0.0, 1.0);
            let x = q * phi;
            made[t * G + g] = x;
            for &(k, v) in &h.inputs {
                used[(t, k)] += x * v;
            }
            if h.heat > 0.0 {
                for &k in &C.fuel_goods {
                    let a = home.fuel[(t, k)];
                    if a > 0.0 {
                        // (this good's share of the town's fuel for heat)
                        let mine = a * (q * h.heat) / ha.max(1e-300);
                        used[(t, k)] += mine * phi;
                        fuel[(t, k)] += mine * phi;
                    }
                }
            }
        }
    }
    (used, fuel, made)
}

/// The heat the town's hands asked for, all goods together.
fn heat_asked(C: &Content, home: &AtHome, t: usize) -> f64 {
    let G = C.G;
    let mut x = 0.0;
    for g in 0..G {
        if let Some(h) = hand_of(C, g) {
            x += home.q[t * G + g] * h.heat;
        }
    }
    x
}

/// What a unit of good `g` would cost town `t`'s market from a works not yet
/// built: the cheapest method the town knows that makes it, at its usual size
/// and the town's productivity in it (as a works opening there would run, and
/// as `prices::open_new` opens a price), its inputs and heat at the prices
/// `p`, its hands at the town's wage, and its plant at the rate and its wear,
/// with the merchants' spread. NaN where the town knows no such method, or
/// one of its goods has no price.
fn next_works(st: &State, C: &Content, P: &Params, t: usize, g: usize, p: &[f64], spread: f64, priced: &dyn Fn(usize, usize) -> bool) -> f64 {
    let G = C.G;
    let mut best = f64::NAN;
    let heat = heat_unit(st, C, P, t, None, p, priced);
    for m in (0..C.M).filter(|&m| st.know[(t, m)] > crate::prices::KNOWN) {
        let Some(&(o, y)) = C.method_outputs[m].first() else { continue };
        if o != g || !(y > 0.0) || !crate::prices::can_source(st, C, t, m) {
            continue;
        }
        // (before the first year's end has learnt anything, the method's own start)
        let prod = st.method_A.get(m).copied().unwrap_or(C.m_A0[m]) * (0.5 + 0.5 * st.know[(t, m)]);
        let (a, h, l) = crate::econ::firm_coefficients(C, &[m], &[C.m_K0[m]], &[prod]);
        let mut run = l[0] * st.wage[t];
        for k in (0..G).filter(|&k| a[(0, k)] != 0.0) {
            run += a[(0, k)] * p[t * G + k];
        }
        if h[0] > 0.0 {
            run += h[0] * heat;
        }
        let bill: f64 = (0..G).filter(|&k| C.m_cap[(m, k)] > 0.0).map(|k| C.m_cap[(m, k)] * p[t * G + k]).sum();
        let bill = crate::firms::plant_worth(bill, run);
        let v = (run + bill * (P.hurdle + P.depreciation) / 12.0) / y / (1.0 - spread);
        if v.is_finite() && v > 0.0 && !(v >= best) {
            best = v;
        }
    }
    best
}

/// An entry of the line's heap: the delivered cost of way `i` of town `s`'s
/// list to town `t`, cheapest first, and the same on every machine at a tie.
#[derive(Clone, Copy, Debug)]
struct Pair {
    d: f64,
    s: u32,
    t: u32,
    i: u32,
}

impl PartialEq for Pair {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Pair {}
impl PartialOrd for Pair {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Pair {
    /// reversed, for the heap to give the cheapest first
    fn cmp(&self, o: &Self) -> Ordering {
        o.d.total_cmp(&self.d).then(o.t.cmp(&self.t)).then(o.s.cmp(&self.s)).then(o.i.cmp(&self.i))
    }
}

/// One good's line over every town: what each way gives each town, and each
/// town's price and what set it.
struct Solved {
    price: Vec<f64>,
    set_by: Vec<u8>,
    need: Vec<f64>,
    /// by way: what it gives, all towns together
    gives: Vec<f64>,
    /// (from, to, load, delivered cost) between towns
    moved: Vec<(usize, usize, f64, f64)>,
    /// (way, to, load, delivered cost): every take, the town's own included
    takes: Vec<(usize, usize, f64, f64)>,
    /// by town: the price at which the month's buyers take only what the shelf
    /// holds, where that is over the price (NaN elsewhere, and for every good
    /// whose shelf is not rationed)
    shelf: Vec<f64>,
    /// the heap's entries taken, for the turn's timer
    pops: u32,
}

/// What `solve` does for a good beside the cost of the last way needed.
#[derive(Clone, Copy, Debug, Default)]
struct Buyers {
    /// Where every way is full and the buyers still ask more at the dearest,
    /// the price is found where those who read it take what the ways give.
    full: bool,
    /// The month's buyers pay no less than the price at which they take only
    /// what the shelf holds (`Solved::shelf`).
    shelf: bool,
}

/// The price above `lo` at which an asking `need(x)`, which falls with the
/// price, is no more than `have`: sought by doubling, then `root` between the
/// last two. None where it is still more at a price a million million times
/// `lo`: those who do not read the price ask more than there is, and no price
/// makes room.
fn above(lo: f64, have: f64, need: &mut dyn FnMut(f64) -> f64) -> Option<f64> {
    if !(lo > 0.0 && lo.is_finite() && have > 0.0) {
        return None;
    }
    let (mut a, mut b) = (lo, lo * 2.0);
    for _ in 0..40 {
        if need(b) <= have {
            return Some(root(a, b, have, need));
        }
        a = b;
        b *= 2.0;
    }
    None
}

/// The line of one good: `ways` with their towns, `lists[s]` the ways of town
/// s cheapest first, `asks` by town, `carried` whether it goes between towns,
/// `reach(s, t)` what a unit's carriage costs from s to t over a unit's cost
/// (`(handling, freight)`: delivered = cost * (1 + handling) + freight), and
/// `hh(t, x)` the households' asking at `x` (None where they buy none).
#[allow(clippy::too_many_arguments)]
fn solve(
    T: usize,
    ways: &[Way],
    lists: &[Vec<usize>],
    active: &[usize],
    asks: &dyn Fn(usize) -> Option<Ask>,
    carried: bool,
    reach: &dyn Fn(usize, usize) -> Option<(f64, f64)>,
    hh: &mut dyn FnMut(usize, f64) -> f64,
    buys: &dyn Fn(usize) -> bool,
    next_works: &dyn Fn(usize) -> f64,
    shelf: f64,
    buyers: Buyers,
    was: &dyn Fn(usize) -> f64,
) -> Solved {
    let mut out = Solved { price: vec![f64::NAN; T], set_by: vec![0; T], need: vec![0.0; T], gives: vec![0.0; ways.len()], moved: Vec::new(), takes: Vec::new(), shelf: vec![f64::NAN; T], pops: 0 };
    let mut left: Vec<f64> = ways.iter().map(|w| w.cap).collect();
    let mut served = vec![0.0f64; T];
    let mut level = vec![f64::NAN; T];
    let mut want = vec![0.0f64; T];
    let mut open = vec![false; T];
    let mut from = vec![0u8; T];
    let mut heap: BinaryHeap<Pair> = BinaryHeap::new();
    let ask: Vec<Option<Ask>> = (0..T).map(asks).collect();
    // what a town would ask at `x`
    let need_at = |t: usize, x: f64, hh: &mut dyn FnMut(usize, f64) -> f64| -> f64 {
        let a = ask[t].unwrap();
        let d = a.fixed + if buys(t) { hh(t, x) } else { 0.0 };
        a.need(d)
    };
    // the first way of s's list from index i on that has some left and may go to t
    let next = |s: usize, t: usize, mut i: usize, left: &[f64]| -> Option<usize> {
        while i < lists[s].len() {
            let w = lists[s][i];
            // (the hand makes for its own town alone; a shelf's surplus is for the others)
            if left[w] > 0.0 && (s == t || ways[w].from != From::Hand) && (s != t || ways[w].from != From::Shelf) {
                return Some(i);
            }
            i += 1;
        }
        None
    };
    let delivered = |s: usize, t: usize, w: usize| -> f64 {
        let c = ways[w].cost;
        if s == t {
            return c;
        }
        match reach(s, t) {
            Some((h, f)) => c * (1.0 + h) + f,
            None => f64::INFINITY,
        }
    };
    let sources: Vec<usize> = active.iter().copied().filter(|&s| !lists[s].is_empty()).collect();
    for &t in active {
        if ask[t].is_none() {
            continue;
        }
        open[t] = true;
        for &s in &sources {
            if s != t && !carried {
                continue;
            }
            if let Some(i) = next(s, t, 0, &left) {
                let d = delivered(s, t, lists[s][i]);
                if d.is_finite() {
                    heap.push(Pair { d, s: s as u32, t: t as u32, i: i as u32 });
                }
            }
        }
    }
    while let Some(Pair { d, s, t, i }) = heap.pop() {
        let (s, t, i) = (s as usize, t as usize, i as usize);
        out.pops += 1;
        if !open[t] {
            continue;
        }
        let w = lists[s][i];
        if !(left[w] > 0.0) {
            if let Some(j) = next(s, t, i + 1, &left) {
                let d = delivered(s, t, lists[s][j]);
                if d.is_finite() {
                    heap.push(Pair { d, s: s as u32, t: t as u32, i: j as u32 });
                }
            }
            continue;
        }
        // a dearer way than any the town has taken: does it still want more at its cost?
        if !(d <= level[t]) {
            let n = need_at(t, d, hh);
            if n <= served[t] * (1.0 + 1e-12) + 1e-15 {
                // it wants no more at this cost: its price lies between its last way's and this one's
                out.price[t] = if level[t].is_nan() {
                    // nothing need be made: the shelf is the last way needed, at what a
                    // kept load is worth (the makers' price next month, less what spoils
                    // and a month's interest), or where the buyers take what it holds
                    // past next month's asking
                    from[t] = 6;
                    let worth = d * ask[t].map_or(0.0, |a| a.keep) * shelf;
                    root(worth, d, 0.0, &mut |x| need_at(t, x, hh))
                } else {
                    from[t] = 4;
                    root(level[t], d, served[t], &mut |x| need_at(t, x, hh))
                };
                out.set_by[t] = from[t];
                out.need[t] = served[t];
                open[t] = false;
                continue;
            }
            level[t] = d;
            want[t] = n;
            from[t] = kind_of(&ways[w], s, t);
        }
        let take = left[w].min(want[t] - served[t]).max(0.0);
        left[w] -= take;
        served[t] += take;
        out.gives[w] += take;
        if s != t && take > 0.0 {
            out.moved.push((s, t, take, d));
        }
        if take > 0.0 {
            out.takes.push((w, t, take, d));
        }
        if want[t] - served[t] <= want[t] * 1e-12 {
            out.price[t] = d;
            out.set_by[t] = from[t];
            out.need[t] = served[t];
            open[t] = false;
            continue;
        }
        heap.push(Pair { d, s: s as u32, t: t as u32, i: i as u32 });
    }
    // every way full and still wanting: the next way is a works to be built
    for &t in active {
        if !open[t] {
            continue;
        }
        out.need[t] = served[t];
        if level[t].is_nan() {
            continue; // no way reaches it: no price from the line
        }
        let top = next_works(t);
        let top = if top > level[t] { top } else { level[t] };
        out.set_by[t] = 5;
        out.price[t] = if buys(t) && need_at(t, top, hh) <= served[t] {
            out.set_by[t] = 4;
            root(level[t], top, served[t], &mut |x| need_at(t, x, hh))
        } else {
            // every way is full and they still ask more at the dearest: the buyers
            // who read the price take what the ways give at the price at which they
            // leave that much for next month (a kept load's worth, upward). They pay
            // it (`Solved::shelf`); the line's price stays the dearest way's cost
            if buyers.full && buys(t) {
                if let Some(x) = above(top, served[t], &mut |x| need_at(t, x, hh)) {
                    out.shelf[t] = x;
                }
            }
            top
        };
    }
    // the month's shelf: its buyers pay no less than the price at which those
    // who read it take only what it holds past the asks that read no price
    if buyers.shelf {
        for &t in active {
            let Some(a) = ask[t] else { continue };
            if !buys(t) {
                continue;
            }
            let room = a.stock - a.fixed;
            let p = out.price[t];
            if p.is_finite() && p > 0.0 {
                if room > 0.0 && hh(t, p) > room * (1.0 + 1e-9) {
                    if let Some(x) = above(p, room, &mut |x| hh(t, x)) {
                        // (the dearer of this and what leaves next month its shelf, above)
                        out.shelf[t] = if out.shelf[t] > x { out.shelf[t] } else { x };
                    }
                }
                continue;
            }
            // no way reaches the town and it holds some: the shelf alone prices it.
            // Where it holds more than is asked, between what a load kept from last
            // month's price is worth and that price; where it holds less, last
            // month's price stands (the line has no cost to go by) and its
            // households pay the price at which they take what it holds
            let p0 = was(t);
            if !(room > 0.0 && p0.is_finite() && p0 > 0.0) {
                continue;
            }
            let x = if hh(t, p0) > room {
                if let Some(x) = above(p0, room, &mut |x| hh(t, x)) {
                    out.shelf[t] = x;
                }
                p0
            } else {
                root(p0 * a.keep * shelf, p0, room, &mut |x| hh(t, x))
            };
            if x.is_finite() && x > 0.0 {
                out.price[t] = x;
                out.set_by[t] = 6;
            }
        }
    }
    out
}

/// Which kind of way way `w` of town `s` is to town `t`: 1 a works, 2
/// brought, 3 the hand, 7 the town's own land.
fn kind_of(w: &Way, s: usize, t: usize) -> u8 {
    match w.from {
        From::Hand => 3,
        _ if s != t => 2,
        From::Land => 7,
        _ => 1,
    }
}

/// The price between `lo` and `hi` at which a town's asking `need(x)`, which
/// falls with the price, is `have`: `lo` where it is no more already, `hi`
/// where it is still more there.
///
/// The search is in logs and keeps the price between one at which more is
/// asked and one at which no more is, until the two are within `ROOT_HELD`;
/// it answers the upper one, so the asking at the answer is never over `have`.
/// Each step tries where a straight line between the two would cross, pulled
/// toward the middle and never further from it than leaves the halvings'
/// count of steps and one more (Oliveira and Takahashi 2020, "An enhancement
/// of the bisection method average performance preserving minmax optimality",
/// from memory): about eight readings of the asking where it bends smoothly,
/// and no more than halving takes where it jumps.
fn root(lo: f64, hi: f64, have: f64, need: &mut dyn FnMut(f64) -> f64) -> f64 {
    if !(lo > 0.0) || !(hi > lo) {
        return hi.max(lo);
    }
    let mut fa = need(lo) - have;
    if !(fa > 0.0) {
        return lo;
    }
    let mut fb = need(hi) - have;
    if fb > 0.0 {
        return hi;
    }
    let (mut a, mut b) = (m::ln(lo), m::ln(hi));
    let wide = b - a;
    if !(wide > 0.0) || !fa.is_finite() || !fb.is_finite() {
        return hi;
    }
    // the halvings that would do it, and one step more allowed
    let (mut halvings, mut w) = (0u32, wide);
    while w > ROOT_HELD && halvings < 80 {
        w *= 0.5;
        halvings += 1;
    }
    let mut span = 0.5 * ROOT_HELD;
    for _ in 0..halvings + 1 {
        span *= 2.0;
    }
    let pull = 0.2 / wide;
    for _ in 0..halvings + 2 {
        if !(b - a > ROOT_HELD) {
            break;
        }
        let mid = 0.5 * (a + b);
        let reach = span - 0.5 * (b - a);
        let straight = (fb * a - fa * b) / (fb - fa);
        let side = if mid >= straight { 1.0 } else { -1.0 };
        let by = pull * (b - a) * (b - a);
        let pulled = if by <= (mid - straight).abs() { straight + side * by } else { mid };
        let x = if (pulled - mid).abs() <= reach { pulled } else { mid - side * reach };
        let y = need(m::exp(x)) - have;
        if y > 0.0 {
            a = x;
            fa = y;
        } else {
            b = x;
            fb = y;
        }
        span *= 0.5;
    }
    m::exp(b)
}

/// How near the two ends of `root`'s search come, in logs of the price: a
/// search's tolerance.
const ROOT_HELD: f64 = 1e-12;

/// The prices of heat in town `t` at the market (`cell` None) or delivered to
/// a cell, at the prices `p` (infinite where no fuel has a price).
fn heat_unit(st: &State, C: &Content, P: &Params, t: usize, cell: Option<usize>, p: &[f64], priced: &dyn Fn(usize, usize) -> bool) -> f64 {
    let G = C.G;
    let fuels = &C.fuel_goods;
    if fuels.is_empty() {
        return f64::INFINITY;
    }
    let fp: Vec<f64> = fuels
        .iter()
        .map(|&k| {
            if !priced(t, k) {
                return f64::INFINITY;
            }
            let pt = p[t * G + k];
            match cell {
                Some(c) => (pt + st.delta[(k, c)]).max(0.25 * pt),
                None => pt,
            }
        })
        .collect();
    if fp.iter().all(|x| !x.is_finite()) {
        return f64::INFINITY;
    }
    let hf: Vec<f64> = fuels.iter().map(|&k| C.heat[k]).collect();
    let mut share = vec![0.0; fuels.len()];
    crate::econ::heat_mix_had(&fp, &hf, P.heat_theta, &fuels_had(st, C, t), &mut share)
}

/// The month's line, found at its start: every made good's price in every
/// town where it has one is set in `st.price` (and what its makers expect,
/// `st.pexp`), and what the month asks of each way is kept in `st.line`.
pub fn month(st: &mut State, C: &Content, P: &Params, hh: Households) {
    st.line_was.land_expect = learn_land(st);
    let mut line = find(st, C, P, hh);
    if checking() {
        line.held = Some(held(st, C, P, &line));
    }
    // (what next month's line starts from, and the year's line: `Was`)
    st.line_was.home_price = line.home_price.clone();
    st.line_was.cost_year = line.cost_year.clone();
    st.line_was.hand_year = line.hand_year.clone();
    st.line_was.fixed_year = line.fixed_year.clone();
    st.line_was.sent_year = line.sent_year.clone();
    let G = C.G;
    for t in 0..st.T_max.min(st.price.rows) {
        for g in (0..G).filter(|&g| line.made[g]) {
            let p = line.price[t * G + g];
            if p.is_finite() && p > 0.0 && crate::prices::has_price(st, t, g) {
                // (a good of the land's: the land hires at the cost of the dearest of
                // its steps any town took, and the good sells for no less at home. Where
                // the shelf is short the month's households pay more, `kitchen`: that
                // price is theirs alone and is not put here)
                let p = match line.land_call.get(t * G + g) {
                    Some(&x) if x.is_finite() && x > p => x,
                    _ => p,
                };
                st.price[(t, g)] = p;
                st.pexp[(t, g)] = p;
                if st.price_anchor.data.len() == st.price.data.len() {
                    // what the works reckon they pay moves a share of the way to the month's price (`sweep::BASIS`)
                    let a = st.price_anchor[(t, g)];
                    st.price_anchor[(t, g)] = if a.is_finite() && a > 0.0 { m::exp(m::ln(a) + sweep::BASIS * (m::ln(p) - m::ln(a))) } else { p };
                    crate::caps!(BasisPace, g, 1.0, p, st.price_anchor[(t, g)]);
                }
            }
        }
    }
    st.line = line;
}

/// What the month's households pay for each good in each town: `base` (the
/// towns' prices, or the shops' offers), but where the month's shelf of a good
/// the land grows is short, the price at which they take only what it holds
/// (`Line::shelf_price`). So a town has two prices for such a good in a dear
/// month, and this one is the kitchens' alone. The works, the land, a load
/// between towns and the books read the town's price, which is the cost of the
/// last way needed; what the kitchens pay over it stays with the merchants who
/// held the shelf. (For an hour on 21 December 2026 it was everybody's price:
/// a works paid it for its inputs, a town's cost of living read it, and where
/// the shelf alone priced a good the land hired on it. A crumb on a shelf then
/// priced the good at what all the town's money for it buys of a crumb, and
/// the next month began from there.) None where no shelf is short.
pub fn kitchen(st: &State, base: &crate::mat::Mat) -> Option<crate::mat::Mat> {
    let line = &st.line;
    let G = line.goods;
    if !line.on || G == 0 || base.cols != G {
        return None;
    }
    let mut out: Option<crate::mat::Mat> = None;
    for (k, &x) in line.shelf_price.iter().enumerate() {
        if !(x.is_finite() && x > 0.0) {
            continue;
        }
        let (t, g) = (k / G, k % G);
        if t < base.rows && base[(t, g)].is_finite() && x > base[(t, g)] {
            out.get_or_insert_with(|| base.clone())[(t, g)] = x;
        }
    }
    out
}

thread_local! {
    static CHECK: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var("ISOSTATE_LINE_CHECK").is_ok_and(|v| !v.is_empty() && v != "0"));
}

/// Every month's line on this thread from now is checked against itself
/// (`Line::held`); `ISOSTATE_LINE_CHECK` sets it for a whole run.
pub fn set_check(on: bool) {
    CHECK.set(on);
}

pub fn checking() -> bool {
    CHECK.get()
}

/// What the line found, against itself at the month's own costs (supply.md:
/// "every way in use costs no more than the price, and every way left idle
/// costs no less"), as shares of the price.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    /// The most a load a town took cost over its price there.
    pub used: f64,
    /// The most a way with some left cost under the price of a town it reaches.
    pub idle: f64,
    /// How many prices the line set.
    pub prices: usize,
    /// The most a town's hands at home were asked over the hours it has, as a
    /// share of them; and the most a home month's price stood over its floor
    /// in a town whose hands were asked for less than its hours, in logs.
    pub home_over: f64,
    pub home_idle: f64,
}

/// What the month's line found for one good in one town, for a probe to print.
#[derive(Clone, Copy, Debug, Default)]
pub struct Found {
    /// the line's price and what set it (`Line::set_by`)
    pub price: f64,
    pub set_by: u8,
    /// the load it needed of the ways, for next month
    pub need: f64,
    /// the asks that read no price as the month opened, and the shelf then
    pub fixed: f64,
    pub stock: f64,
    /// what its households ask at the line's price
    pub homes: f64,
    /// what its land was reckoned to bring, and the price its land hires at
    pub reck: f64,
    pub call: f64,
    /// the price at which the month's buyers take only what the shelf holds
    pub shelf: f64,
    /// what the line sent away from the town and brought to it
    pub sent: f64,
    pub brought: f64,
    /// its two groups of households as the line met them: heads, money a head
    /// for goods, food at hand a head, the worth of a shilling they chose at and
    /// the share of their floors their money reached
    pub groups: [[f64; 5]; 2],
}

impl Line {
    /// What the line found for good `g` in town `t` (`Found`).
    pub fn found(&self, st: &State, t: usize, g: usize) -> Found {
        let G = self.goods;
        let k = t * G + g;
        if !self.on || t >= self.towns || g >= G {
            return Found::default();
        }
        let price = self.price[k];
        let homes = match self.chosen.get(t).and_then(|c| c.as_ref()) {
            Some(c) if price.is_finite() && !self.serving[g].is_empty() && t < self.hh.towns.len() => {
                let row = &self.offered[t * G..(t + 1) * G];
                if self.land.get(g).copied().unwrap_or(false) {
                    self.hh.one_sought(t, c, &self.serving[g], row, g, price, &|k| 1.0 - land_share(st, t, k), &mut Vec::new())
                } else {
                    self.hh.one(t, c, &self.serving[g], row, g, price)
                }
            }
            _ => 0.0,
        };
        Found {
            price,
            set_by: self.set_by[k],
            need: self.need[k],
            fixed: self.asks[k].fixed,
            stock: self.asks[k].stock,
            homes,
            reck: self.land_reck.get(k).copied().unwrap_or(0.0),
            call: self.land_call.get(k).copied().unwrap_or(f64::NAN),
            shelf: self.shelf_price.get(k).copied().unwrap_or(f64::NAN),
            sent: self.sent[k],
            brought: self.brought[k].iter().map(|x| x.1).sum(),
            groups: match (self.hh.towns.get(t), self.chosen.get(t).and_then(|c| c.as_ref())) {
                (Some(tw), Some(c)) => [0, 1].map(|i| [tw.heads[i], if tw.heads[i] > 0.0 { tw.money[i] / tw.heads[i] } else { 0.0 }, tw.held[i].first().copied().unwrap_or(0.0), c.ch[i].lam, c.ch[i].below]),
                _ => [[0.0; 5]; 2],
            },
        }
    }
}

/// The line `line`, found on `st` this month, checked against itself.
fn held(st: &State, C: &Content, P: &Params, line: &Line) -> Held {
    let (T, G) = (line.towns, line.goods);
    let mut h = Held::default();
    let freight: Vec<f64> = (0..T).map(|s| if st.town_active[s] { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    let price = |t: usize, g: usize| line.price[t * G + g];
    for g in (0..G).filter(|&g| line.made[g]) {
        for &(_, t, q, d) in &line.takes[g] {
            let p = price(t, g);
            if q > 0.0 && p.is_finite() && p > 0.0 {
                h.used = h.used.max((d - p) / p);
            }
        }
        let traded = C.traded.get(g).copied().unwrap_or(true);
        for (w, way) in line.ways[g].iter().enumerate() {
            let left = way.cap - line.gives[g][w];
            if !(left > 1e-9 * way.cap.min(1e12).max(1e-12)) {
                continue;
            }
            let s = way.town;
            for t in (0..T).filter(|&t| st.town_active[t] && price(t, g).is_finite()) {
                if t != s && (!traded || way.from == From::Hand) || t == s && way.from == From::Shelf {
                    continue;
                }
                let d = if t == s {
                    way.cost
                } else {
                    let c = st.town_cost[(s, t)];
                    if !c.is_finite() {
                        continue;
                    }
                    way.cost * (1.0 + P.handling) + freight[s] * C.weight[g] * c
                };
                let p = price(t, g);
                h.idle = h.idle.max((p - d) / p);
            }
        }
    }
    h.prices = (0..T * G).filter(|&k| line.made[k % G] && line.price[k].is_finite() && line.price[k] > 0.0).count();
    for t in 0..T.min(line.home.len()) {
        let has = line.home[t];
        if !(has > 0.0) {
            continue;
        }
        let r = line.home_asked[t] / has;
        h.home_over = h.home_over.max(r - 1.0);
        if r < 1.0 - HOME_HELD {
            h.home_idle = h.home_idle.max(m::ln(line.home_price[t]) - m::ln(line.home_floor[t]));
        }
    }
    h
}

/// The month's line on the state as it stands: laid out here, played as one
/// sweep (`sweep::sweep`) from the prices the last month left and what last
/// month's line left (`State::line_was`), and read off for the month.
pub fn find(st: &State, C: &Content, P: &Params, hh: Households) -> Line {
    use crate::turn_times::{lap, Step};
    let mut laps = crate::turn_times::laps();
    let (T, G) = (st.T_max.min(st.price.rows), C.G);
    let made = made_goods(C);
    let (order, mut reads) = upstream_first(C, &made);
    let year = year_of(st, C);
    let spread = P.merchant_spread.clamp(0.0, 0.99);
    let active: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    let priced = |t: usize, g: usize| crate::prices::has_price(st, t, g);
    let p: Vec<f64> = st.price.data[..T * G].to_vec();
    // the land's goods on the line
    let land = land_goods(C);
    let runs = runs(st, C, P, &made, &land);
    // what each works' plant can give with all its hands come (`Line::plant`)
    let mut plant = vec![0.0; st.f_alive.len()];
    for r in &runs {
        if r.f < plant.len() {
            plant[r.f] = st.f_K[r.f] * r.yld * r.fill;
        }
    }
    let mut run_ix = vec![usize::MAX; st.F_count];
    for (i, r) in runs.iter().enumerate() {
        run_ix[r.f] = i;
    }
    let mut by_good: Vec<Vec<usize>> = vec![Vec::new(); G];
    for (r, run) in runs.iter().enumerate() {
        by_good[run.good].push(r);
    }
    let loss = crate::tree::month_loss(C, P);
    let serving = crate::wants::serving(&hh.servers, G);
    // the land's month up its slope
    let slope = land.iter().any(|&x| x).then(|| land::Slope::lay(st, C, P, &land));
    // what a good's line reads beside its inputs and fuels: the goods that serve
    // a need with it
    for g in (0..G).filter(|&g| made[g]) {
        for &s in &serving[g] {
            reads[g].extend(hh.servers[s].iter().map(|x| x.0).filter(|&k| k != g && k < G && made[k]));
        }
        reads[g].sort_unstable();
        reads[g].dedup();
    }
    // the asks that do not read the price: last month's other buyers' (`Was::fixed`). The
    // works' and the hands' are asked again of the goods, pass by pass, from what the line
    // asks them to make (`made_in` below)
    let mut asks = vec![Ask { fixed: 0.0, stock: 0.0, keep: 0.0 }; T * G];
    let fixed_was = &st.line_was.fixed;
    for &t in &active {
        for g in (0..G).filter(|&g| made[g]) {
            let k = t * G + g;
            let fixed = fixed_was.get(t * st.price.cols + g).copied().filter(|x| x.is_finite()).unwrap_or(0.0).max(0.0);
            asks[k] = Ask { fixed, stock: st.inv[(t, g)].max(0.0), keep: (1.0 - loss[g]).clamp(0.0, 1.0) };
        }
    }
    // the hands that can make each good, by town
    let hand_ok: Vec<bool> = (0..G).map(|g| made[g] && hand_can(C, st, g, year)).collect();
    // the hours at home: what each town's households have of their own, the
    // least a month of it is paid (its people's pay at the town's wage), and
    // its price, found with the goods' (a bracket in logs, a town at a time)
    let mut home = vec![0.0; T];
    let mut home_floor = vec![f64::NAN; T];
    for &t in &active {
        let (months, hands) = crate::who_works::home(st, P, t);
        if months > 0.0 && hands > 0.0 && st.wage[t] > 0.0 {
            home[t] = months;
            home_floor[t] = st.wage[t] * hands / months;
        }
    }
    // (a month at home's price starts at last month's, never under the floor)
    let was = |t: usize| -> f64 {
        match st.line_was.home_price.get(t).copied() {
            Some(x) if x.is_finite() && x > 0.0 => x.max(home_floor[t]),
            _ => home_floor[t],
        }
    };
    let omega: Vec<f64> = (0..T).map(|t| if home[t] > 0.0 { was(t) } else { f64::NAN }).collect();
    // the most a month at home's price stands over its floor (`HOME_REACH`)
    let om_top: Vec<f64> = (0..T).map(|t| if home[t] > 0.0 { m::ln(home_floor[t] * HOME_REACH) } else { f64::NAN }).collect();
    let fuels_made: Vec<usize> = C.fuel_goods.clone();
    let heat_of: Vec<f64> = fuels_made.iter().map(|&k| C.heat[k]).collect();
    let mut line = Line {
        on: true,
        towns: T,
        goods: G,
        made: made.clone(),
        run: vec![0.0; st.f_alive.len()],
        give: vec![0.0; st.f_alive.len()],
        fill: vec![1.0; st.f_alive.len()],
        hand: vec![0.0; T * G],
        hand_cost: vec![f64::NAN; T * G],
        price: vec![f64::NAN; T * G],
        need: vec![0.0; T * G],
        set_by: vec![0; T * G],
        shelf_price: vec![f64::NAN; T * G],
        land_call: vec![f64::NAN; T * G],
        land_reck: vec![0.0; T * G],
        land_reach: vec![f64::NAN; T * G],
        land_bound: vec![false; T * G],
        land: land.clone(),
        shelf_sent: vec![0.0; T * G],
        ways: vec![Vec::new(); G],
        takes: vec![Vec::new(); G],
        gives: vec![Vec::new(); G],
        brought: vec![Vec::new(); T * G],
        sent: vec![0.0; T * G],
        asks: asks.clone(),
        next: vec![f64::NAN; T * G],
        serving: serving.clone(),
        shelf: 1.0 / (1.0 + P.hurdle / 12.0),
        home: home.clone(),
        home_floor: home_floor.clone(),
        way_of: vec![u32::MAX; st.f_alive.len()],
        bid: vec![f64::INFINITY; st.f_alive.len()],
        plant,
        ..Line::default()
    };
    let traded: Vec<bool> = (0..G).map(|g| C.traded.get(g).copied().unwrap_or(true)).collect();
    let freight: Vec<f64> = (0..T).map(|s| if st.town_active[s] { crate::carriage::freight_at(st, P, s) } else { 0.0 }).collect();
    let offered = {
        let mut o = p.clone();
        for t in 0..T {
            for g in 0..G {
                if !priced(t, g) {
                    o[t * G + g] = f64::INFINITY;
                }
            }
        }
        o
    };
    lap(&mut laps, Step::LineSetup);
    // every way costed from what its maker reckons it pays for the made goods
    // (`State::price_anchor`, `sweep::BASIS`), the land's goods at their price
    let basis: Vec<f64> = (0..T * G)
        .map(|k| match st.price_anchor.data.get(k) {
            Some(&a) if made[k % G] && a.is_finite() && a > 0.0 && st.price_anchor.data.len() == st.price.data.len() => a,
            _ => p[k],
        })
        .collect();
    let laid = sweep::Laid {
        T,
        G,
        order: &order,
        runs: &runs,
        run_ix: &run_ix,
        by_good: &by_good,
        asks: &asks,
        hand_ok: &hand_ok,
        home: &home,
        home_floor: &home_floor,
        om_top: &om_top,
        active: &active,
        serving: &serving,
        traded: &traded,
        freight: &freight,
        fuels: &fuels_made,
        heat_of: &heat_of,
        spread,
        shelf: line.shelf,
        land: &land,
        slope: slope.as_ref(),
    };
    let sweep::Swept { kept, chosen, made_in, home_asked, omega, pops, reach } = sweep::sweep(st, C, P, &hh, &laid, &basis, &offered, &omega, &priced);
    line.land_reach = reach;
    lap(&mut laps, Step::LineSolve);
    let last: Option<Vec<(Solved, Vec<Way>)>> = kept.into_iter().collect();
    // what the line asks of every way
    if let Some(all) = last {
        for (j, (solved, ways)) in all.into_iter().enumerate() {
            let g = order[j];
            for &t in &active {
                let k = t * G + g;
                line.price[k] = solved.price[t];
                line.need[k] = solved.need[t];
                line.set_by[k] = solved.set_by[t];
                line.shelf_price[k] = solved.shelf[t];
                #[cfg(feature = "caps-count")]
                if solved.price[t].is_finite() && solved.price[t] > 0.0 {
                    // (what is asked at the price, against what every way together gives it)
                    crate::caps!(LineFull, g, 1.0, if solved.set_by[t] == 5 { 2.0 } else { 1.0 }, 1.0);
                    if land[g] {
                        let (p, x) = (solved.price[t], if solved.shelf[t].is_finite() { solved.shelf[t].max(solved.price[t]) } else { solved.price[t] });
                        crate::caps!(KitchenShort, g, 1.0, x, p);
                        let top = line.land_reach.get(k).copied().unwrap_or(f64::NAN);
                        crate::caps!(LandReach, g, 1.0, if p >= top * (1.0 - 1e-9) { x.max(p * (1.0 + 1e-6)) } else { p }, p);
                    }
                }
            }
            // what each way's unit cost under the price where it sold best, at its own town
            let mut room_w = vec![f64::NEG_INFINITY; ways.len()];
            for &(w, t, q, d) in &solved.takes {
                let x = solved.price[t];
                if q > 0.0 && x.is_finite() {
                    let r = if t == ways[w].town { x - d } else { (x - d) / (1.0 + P.handling) };
                    room_w[w] = room_w[w].max(r);
                }
            }
            for (w, way) in ways.iter().enumerate() {
                if let From::Works(f) = way.from {
                    if let Some(r) = run_ix.get(f).and_then(|&i| runs.get(i)) {
                        if f < line.bid.len() && r.hours > 0.0 && room_w[w].is_finite() {
                            let b = st.wage[r.town] + room_w[w].max(0.0) * (1.0 - spread) * r.yld / r.hours;
                            line.bid[f] = if line.bid[f].is_finite() { line.bid[f].max(b) } else { b };
                        }
                    }
                }
            }
            for (w, way) in ways.iter().enumerate() {
                match way.from {
                    From::Works(f) => {
                        // the share of its capacity it aims at so that the hands that come
                        // to it at the hiring's pace work up what the line gives it; one with
                        // more hands than that aims at what it gives, and sheds them at the
                        // hiring's pace
                        if let Some(r) = run_ix.get(f).and_then(|&i| runs.get(i)) {
                            let (K, kf) = (st.f_K[f], P.labor_adjust_firm);
                            let gave = solved.gives[w];
                            let x = if r.fill > 0.0 { gave / (r.yld * r.fill) } else { 0.0 };
                            let u = if r.hours > 0.0 && r.fill > 0.0 && kf > 0.0 && K > 0.0 && x * r.hours * r.fill > r.had {
                                (r.had + (x * r.hours * r.fill - r.had) / kf) / (K * r.hours * r.fill)
                            } else {
                                x / K
                            };
                            if f < line.run.len() && u.is_finite() {
                                line.run[f] = u.clamp(0.0, 1.0);
                                line.give[f] = (x / K).clamp(0.0, 1.0);
                                line.fill[f] = r.fill;
                            }
                        }
                    }
                    From::Hand => {
                        line.hand[way.town * G + g] = solved.gives[w];
                        line.hand_cost[way.town * G + g] = way.cost;
                    }
                    _ => {}
                }
            }
            // the land: what it is reckoned to bring, and the dearest of its steps
            // taken; and what went from the shelf
            for (w, way) in ways.iter().enumerate() {
                let k = way.town * G + g;
                if way.from == From::Land && solved.gives[w] > 0.0 {
                    line.land_reck[k] += solved.gives[w];
                    line.land_call[k] = if line.land_call[k] > way.cost { line.land_call[k] } else { way.cost };
                    if way.cost >= line.land_reach[k] * (1.0 - 1e-12) && solved.gives[w] >= way.cap * (1.0 - 1e-9) {
                        line.land_bound[k] = true;
                    }
                } else if way.from == From::Shelf {
                    line.shelf_sent[k] += solved.gives[w];
                }
            }
            let mut by_pair: BTreeMap<(usize, usize), f64> = BTreeMap::new();
            for &(s, t, q, d) in &solved.moved {
                *by_pair.entry((s, t)).or_default() += q;
                line.brought[t * G + g].push((d, q));
                line.sent[s * G + g] += q;
            }
            for ((s, t), q) in by_pair {
                line.flows.push((s, t, g, q));
            }
            line.takes[g] = solved.takes;
            line.gives[g] = solved.gives;
            for (w, way) in ways.iter().enumerate() {
                if let From::Works(f) = way.from {
                    if f < line.way_of.len() && line.way_of[f] == u32::MAX {
                        line.way_of[f] = w as u32;
                    }
                }
            }
            line.ways[g] = ways;
        }
    }
    for &t in &active {
        for g in (0..G).filter(|&g| made[g]) {
            line.next[t * G + g] = next_works(st, C, P, t, g, &basis, spread, &priced);
        }
    }
    // the capacity on order, at what a run of the works that ordered it will cost
    for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_order_K.get(f).is_some_and(|&k| k > 1e-9)) {
        let K = if st.f_K[f] > 1e-9 { st.shop_K(f) } else { st.f_order_K[f] };
        let Some(run) = run_of(st, C, P, &made, &land, f, K) else { continue };
        if let Some(c) = unit_cost(st, C, P, &run, &basis, &priced, spread) {
            line.pending.push((run.town, run.good, c, st.f_order_K[f] * run.yld));
            line.pending_at.entry((run.town, run.good)).or_default().push((c, st.f_order_K[f] * run.yld));
        }
    }
    line.home_price = omega;
    line.home_asked = home_asked;
    // (a plan reads the works' and the hands' inputs among the asks)
    for (a, x) in line.asks.iter_mut().zip(&made_in) {
        a.fixed += x;
    }
    // the year's line: a twelfth of the way from last month's means to this month's.
    // A works that stands no more keeps none; one the month did not cost keeps its year's.
    {
        let was = &st.line_was;
        let mean = |old: Option<&f64>, new: f64| match old {
            Some(&y) if y.is_finite() && new.is_finite() => y + (new - y) / YEAR,
            Some(&y) if y.is_finite() => y,
            _ => new,
        };
        line.cost_year = (0..st.f_alive.len())
            .map(|f| {
                if !st.f_alive[f] {
                    return f64::NAN;
                }
                let now = match run_ix.get(f).and_then(|&i| runs.get(i)) {
                    Some(r) => line.cost_of(f, r.good).unwrap_or(f64::NAN),
                    None => f64::NAN,
                };
                mean(was.cost_year.get(f), now)
            })
            .collect();
        line.hand_year = (0..T * G).map(|k| mean(was.hand_year.get(k), line.hand_cost[k])).collect();
        line.fixed_year = (0..T * G).map(|k| mean(was.fixed_year.get(k), line.asks[k].fixed)).collect();
        line.sent_year = (0..T * G).map(|k| mean(was.sent_year.get(k), line.sent[k])).collect();
    }
    line.offered = offered;
    line.chosen = chosen;
    line.hh = hh;
    lap(&mut laps, Step::LineEnd);
    crate::turn_times::add_calls(Step::LinePops, 0.0, pops);
    line
}

// ---------------------------------------------------------------- a plan on the line

/// What a plan reads on the line: the price it would leave in its town and
/// what it would sell there in a month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left {
    pub price: f64,
    pub sold: f64,
}

impl Line {
    /// What a plan reads a way of the month's line to give: a standing works at
    /// its plant, since by the time a plan's works opens its hands have come.
    fn plan_cap(&self, w: &Way) -> f64 {
        match w.from {
            From::Works(f) => self.plant.get(f).copied().unwrap_or(0.0).max(w.cap),
            _ => w.cap,
        }
    }

    /// Town `t`'s ways of good `g` as a plan reads them, (cost, load): its
    /// works at their plant and at what a unit cost them over the year, its
    /// hands at the year's cost, and what was brought this month.
    fn plan_ways(&self, t: usize, g: usize) -> Vec<(f64, f64)> {
        let k = t * self.goods + g;
        let mut ways: Vec<(f64, f64)> = self.ways[g].iter().filter(|w| w.town == t).map(|w| self.plan_way(k, w)).collect();
        ways.extend(self.brought[k].iter().copied());
        ways
    }

    /// One of a town's ways as a plan reads it, (cost, load) (`plan_ways`);
    /// `k` is the town's and the good's place.
    fn plan_way(&self, k: usize, w: &Way) -> (f64, f64) {
        let kept = |v: Option<&f64>, now: f64| match v {
            Some(&c) if c.is_finite() && c > 0.0 => c,
            _ => now,
        };
        let cost = match w.from {
            From::Works(f) => kept(self.cost_year.get(f), w.cost),
            From::Hand => kept(self.hand_year.get(k), w.cost),
            _ => w.cost,
        };
        (cost, self.plan_cap(w))
    }

    /// What town `t`'s buyers ask of the makers of good `g` at the price `x`
    /// as a plan reads them: the year's asks that do not read the price, the
    /// households along the month's choice and what the town's ways sent away
    /// over the year, with nothing taken off for the shelf (over a year what
    /// is bought is made).
    fn plan_need(&self, t: usize, g: usize, x: f64) -> f64 {
        let G = self.goods;
        let k = t * G + g;
        let buys = !self.serving[g].is_empty() && self.chosen.get(t).is_some_and(|c| c.is_some()) && t < self.hh.towns.len();
        let hh = if buys { self.hh.one(t, self.chosen[t].as_ref().unwrap(), &self.serving[g], &self.offered[t * G..(t + 1) * G], g, x) } else { 0.0 };
        let fixed = self.fixed_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.asks[k].fixed);
        let sent = self.sent_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.sent[k]);
        fixed + hh + sent
    }

    /// A plan's reading of town `t`'s buyers of good `g` at the price `x`, by
    /// part, for a trace (`plan_need` is their sum): the year's asks that do
    /// not read the price, the households at `x`, and what the town's ways
    /// sent away over the year.
    pub fn plan_reads(&self, t: usize, g: usize, x: f64) -> (f64, f64, f64) {
        let k = t * self.goods + g;
        let fixed = self.fixed_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.asks[k].fixed);
        let sent = self.sent_year.get(k).copied().filter(|v| v.is_finite()).unwrap_or(self.sent[k]);
        (fixed, self.plan_need(t, g, x) - fixed - sent, sent)
    }

    /// Town `t`'s ways of good `g` as a plan reads them, for a trace: (cost,
    /// load), its own at their plant and what came in (`plan_ways`).
    pub fn plan_reads_ways(&self, t: usize, g: usize) -> Vec<(f64, f64)> {
        self.plan_ways(t, g)
    }

    /// What a unit of works `f`'s good costs it at the market as a plan of
    /// its own reads it: over the year, or the month's where it has no year yet.
    pub fn plan_cost_of(&self, f: usize, g: usize) -> Option<f64> {
        let now = self.cost_of(f, g)?;
        Some(match self.cost_year.get(f) {
            Some(&c) if c.is_finite() && c > 0.0 => c,
            _ => now,
        })
    }

    /// The share of works `f`'s plant that its town `t`'s year's line of its
    /// good `g` has need of at the lowest price that pays its keep, `keep` a
    /// unit over its run: what the buyers ask at that price, past what the
    /// ways before it on the line can give (every way that costs less, the
    /// works of its own cost that stand before it, and the capacity on order
    /// at less), as a share of what its plant gives. Nought: the buyers are
    /// served before the line comes to it at any price that would keep it.
    /// None where the line did not cost it or prices no such good there.
    pub fn needed(&self, t: usize, g: usize, f: usize, keep: f64) -> Option<f64> {
        if !self.on || t >= self.towns || g >= self.goods || !self.made[g] || !self.price[t * self.goods + g].is_finite() {
            return None;
        }
        let cost = self.plan_cost_of(f, g)?;
        let cap = self.plant.get(f).copied().filter(|&c| c > 0.0)?;
        let k = t * self.goods + g;
        let (mut before, mut seen) = (0.0, false);
        for w in self.ways[g].iter().filter(|w| w.town == t) {
            if w.from == From::Works(f) {
                seen = true;
                continue;
            }
            let (c, q) = self.plan_way(k, w);
            if c < cost || (c == cost && !seen) {
                before += q;
            }
        }
        for &(c, q) in &self.brought[k] {
            if c < cost {
                before += q;
            }
        }
        if let Some(orders) = self.pending_at.get(&(t, g)) {
            for &(c, q) in orders {
                if c < cost && q > 0.0 {
                    before += q;
                }
            }
        }
        let at = self.plan_need(t, g, (cost + keep).max(0.0));
        Some(((at - before) / cap).clamp(0.0, 1.0))
    }

    /// Town `t`'s line of good `g` walked down with no plan on it (`Walk`),
    /// as it stands with the capacity on order there.
    fn walk(&self, t: usize, g: usize) -> std::sync::Arc<Walk> {
        if let Some(w) = self.walks.0.lock().unwrap_or_else(|e| e.into_inner()).get(&(t, g)) {
            return w.clone();
        }
        let k = t * self.goods + g;
        let mut ways = self.plan_ways(t, g);
        if let Some(orders) = self.pending_at.get(&(t, g)) {
            ways.extend(orders.iter().copied().filter(|&(c, q)| c.is_finite() && c > 0.0 && q > 0.0));
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = ways.len();
        let a = self.asks[k];
        let mut need = |x: f64| self.plan_need(t, g, x);
        let mut walk = Walk { before: Vec::with_capacity(n + 1), need: vec![f64::NAN; n], end: n, price: f64::NAN, ways: Vec::new() };
        let (mut served, mut level, mut want) = (0.0, f64::NAN, 0.0);
        for (i, &(c, q)) in ways.iter().enumerate() {
            walk.before.push((served, level, want));
            if !(c <= level) {
                let at = need(c);
                walk.need[i] = at;
                if at <= served * (1.0 + 1e-12) + 1e-15 {
                    walk.price = if level.is_nan() { root(c * a.keep * self.shelf, c, 0.0, &mut need) } else { root(level, c, served, &mut need) };
                    walk.end = i;
                    break;
                }
                level = c;
                want = at;
            }
            let take = q.min(want - served).max(0.0);
            served += take;
            if want - served <= want * 1e-12 {
                walk.price = c;
                walk.end = i;
                break;
            }
        }
        if walk.end == n {
            walk.before.push((served, level, want));
        }
        walk.ways = ways;
        let walk = std::sync::Arc::new(walk);
        self.walks.0.lock().unwrap_or_else(|e| e.into_inner()).insert((t, g), walk.clone());
        walk
    }

    /// The price a works of good `g` in town `t` would leave, costing `cost` a
    /// unit at the town's market and giving `cap` a month, and what it would
    /// sell there: the town's line as the month found it, with the capacity
    /// on order in the town (at the cost of a run of the works that ordered
    /// it) and this plan on it, one more way in its place by its cost. The
    /// town's buyers are those of the month and the loads its ways sent to
    /// other towns; the households are read along their choice. The line
    /// below the plan's place is walked once for all the plans that read it
    /// (`walk`), and each plan read from its place on. None where the line
    /// does not price the good there.
    pub fn left(&self, t: usize, g: usize, cost: f64, cap: f64) -> Option<Left> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !(cost.is_finite() && cost > 0.0 && cap > 0.0) {
            return None;
        }
        let k = t * G + g;
        if !self.price[k].is_finite() {
            return None;
        }
        let walk = self.walk(t, g);
        // the plan's place: after every way that costs no more
        let j = walk.ways.partition_point(|w| w.0 <= cost);
        if walk.end < j {
            // the buyers are served before the line comes to it
            return walk.price.is_finite().then_some(Left { price: walk.price, sold: 0.0 });
        }
        let a = self.asks[k];
        let mut need = |x: f64| self.plan_need(t, g, x);
        let (mut served, mut level, mut want) = walk.before[j];
        let mut mine = 0.0;
        let price = 'walk: {
            if !(cost <= level) {
                let at = need(cost);
                if at <= served * (1.0 + 1e-12) + 1e-15 {
                    break 'walk if level.is_nan() { root(cost * a.keep * self.shelf, cost, 0.0, &mut need) } else { root(level, cost, served, &mut need) };
                }
                level = cost;
                want = at;
            }
            let take = cap.min(want - served).max(0.0);
            served += take;
            mine += take;
            if want - served <= want * 1e-12 {
                break 'walk cost;
            }
            for (i, &(c, q)) in walk.ways.iter().enumerate().skip(j) {
                if !(c <= level) {
                    let at = if walk.need[i].is_nan() { need(c) } else { walk.need[i] };
                    if at <= served * (1.0 + 1e-12) + 1e-15 {
                        break 'walk root(level, c, served, &mut need);
                    }
                    level = c;
                    want = at;
                }
                let take = q.min(want - served).max(0.0);
                served += take;
                if want - served <= want * 1e-12 {
                    break 'walk c;
                }
            }
            // every way full: the price stands at the next works to be built, as the month's did
            let top = self.next[k];
            let top = if top > level { top } else { level };
            let buys = !self.serving[g].is_empty() && self.chosen.get(t).is_some_and(|c| c.is_some()) && t < self.hh.towns.len();
            if buys && need(top) <= served { root(level, top, served, &mut need) } else { top }
        };
        price.is_finite().then_some(Left { price, sold: mine })
    }

    /// The load a month a plan is worth building to, in town `t` for good `g`,
    /// costing `cost` a unit to run and `charge` a unit for its plant at the rate
    /// and wear and its ground, and holding at most `most`: of the loads that leave
    /// the price at one of the town's dearer ways (it takes all the need that way
    /// now meets, and no more) or at the next works to be built (it takes all the
    /// need above every way), the one that earns most over its costs and charge.
    /// None where no load earns anything over them.
    pub fn size(&self, t: usize, g: usize, cost: f64, charge: f64, most: f64, orders: &[(f64, f64)]) -> Option<f64> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !(cost.is_finite() && cost > 0.0 && charge >= 0.0 && most > 0.0) {
            return None;
        }
        let k = t * G + g;
        let mut ways = self.plan_ways(t, g);
        ways.extend(orders.iter().copied().filter(|&(c, q)| c.is_finite() && c > 0.0 && q > 0.0));
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        let need = |x: f64| -> f64 { self.plan_need(t, g, x) };
        let (mut best, mut below) = ((0.0f64, 0.0f64), 0.0);
        let mut weigh = |w: f64, below: f64| {
            if w > cost + charge {
                let load = (need(w) - below).min(most);
                let worth = (w - cost - charge) * load;
                if load > 0.0 && worth > best.0 {
                    best = (worth, load);
                }
            }
        };
        let mut last = f64::NAN;
        for &(c, q) in &ways {
            if c > cost && c != last {
                weigh(c, below);
            }
            below += if q.is_finite() { q } else { f64::INFINITY };
            last = c;
        }
        let top = self.next[k];
        let top = if top > last || last.is_nan() { top } else { last };
        if top.is_finite() && below.is_finite() {
            weigh(top, below);
        }
        (best.1 > 0.0).then_some(best.1)
    }

    /// The capacity on order in town `t` for good `g`: (cost a unit, load a month).
    pub fn orders_at(&self, t: usize, g: usize) -> Vec<(f64, f64)> {
        self.pending_at.get(&(t, g)).cloned().unwrap_or_default()
    }

    /// A plan taken: its works, costing `cost` a unit and giving `cap` a
    /// month of good `g` in town `t`, is on order, and the plans after it
    /// read the line with it.
    pub fn order(&mut self, t: usize, g: usize, cost: f64, cap: f64) {
        if self.on && cost.is_finite() && cost > 0.0 && cap > 0.0 {
            self.pending.push((t, g, cost, cap));
            self.pending_at.entry((t, g)).or_default().push((cost, cap));
            self.walks.0.get_mut().unwrap_or_else(|e| e.into_inner()).remove(&(t, g));
        }
    }

    /// The most a plan of good `g` in town `t` could leave the price at
    /// (`left`), with `orders` on order: the dearest of the town's ways, and
    /// past every way the next works to be built. None where the line does
    /// not price it there.
    pub fn most(&self, t: usize, g: usize, orders: &[(f64, f64)]) -> Option<f64> {
        let (T, G) = (self.towns, self.goods);
        if !self.on || t >= T || g >= G || !self.made[g] || !self.price[t * G + g].is_finite() {
            return None;
        }
        let k = t * G + g;
        let mut top = self.price[k];
        for &(c, _) in &self.plan_ways(t, g) {
            if c.is_finite() {
                top = top.max(c);
            }
        }
        for w in self.ways[g].iter().filter(|w| w.town == t) {
            top = top.max(w.cost);
        }
        for &(c, _) in orders {
            if c.is_finite() {
                top = top.max(c);
            }
        }
        if self.next[k] > top {
            top = self.next[k];
        }
        Some(top)
    }

    /// What a unit of works `f`'s good cost it at the market, as the month's
    /// line costed its run (None where the line did not cost it).
    pub fn cost_of(&self, f: usize, g: usize) -> Option<f64> {
        let w = self.ways.get(g)?.get(*self.way_of.get(f)? as usize)?;
        (w.from == From::Works(f)).then_some(w.cost)
    }

    /// The price the line set for good `g` in town `t` (NaN: none).
    pub fn price_at(&self, t: usize, g: usize) -> f64 {
        if !self.on || t >= self.towns || g >= self.goods {
            return f64::NAN;
        }
        self.price[t * self.goods + g]
    }
}
