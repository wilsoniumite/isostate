//! The run from 1750 to 2050 by decade (stage 3, docs/designs/matter-inventions.md).
//!
//! Each decade: the know-how of history's years (stage 1's and 2's keys at the
//! years their tables give, each invention at its own), the hottest furnace and
//! the best engine of the time; people by a stated stand-in (the settled
//! island's 135,000 in 1750, growing as Britain's people did and are projected
//! to); demand a head by a stated stand-in (stage 2's basket of needs between
//! its eras, and the top layer's services); one region, its land and deposits
//! either the generic endowment over its area or one played area of stage 2s,
//! as one place (no haulage between its sites).
//!
//! The solve is the cost recursion with the choice of technique (Leontief 1936;
//! Sraffa 1960), joint products charged whole to each output, with a rent on
//! every site that has a capacity found by tatonnement: the recursion prices
//! the menu at the rents, the demand is traced down the chosen rows to every
//! row's level (the quantity side), each site's use is set against its
//! capacity, a site over its capacity has its rent raised and one under it with
//! a rent has it lowered, until every site is within its capacity. The linear
//! programme is the check on it (`check_lp`).

use std::collections::BTreeMap;

use crate::capability::{Capability, KEYS as KEYS1};
use crate::inventions::Top;
use crate::menu::Menu;
use crate::picture::{palette, Image};
use crate::principles::{Principles, KEYS as KEYS2};
use crate::solve::{self, Joint, Prices};
use crate::{needs, Data};

/// The decades of the run.
pub fn decades() -> Vec<i32> {
    (0..=30).map(|i| 1750 + 10 * i).collect()
}

/// Piecewise linear in the year through (year, value) anchors; flat past the ends.
pub fn lerp(anchors: &[(i32, f64)], y: i32) -> f64 {
    if y <= anchors[0].0 {
        return anchors[0].1;
    }
    for w in anchors.windows(2) {
        if y <= w[1].0 {
            let t = (y - w[0].0) as f64 / (w[1].0 - w[0].0) as f64;
            return w[0].1 + t * (w[1].1 - w[0].1);
        }
    }
    anchors[anchors.len() - 1].1
}

/// As `lerp`, in the logarithm (for what grows by a share a year).
pub fn loglerp(anchors: &[(i32, f64)], y: i32) -> f64 {
    let la: Vec<(i32, f64)> = anchors.iter().map(|&(a, v)| (a, v.max(1e-30).ln())).collect();
    lerp(&la, y).exp()
}

/// People in the region: the settled island's 135,000 in 1750 grown as Great Britain's people grew
/// (6.5 million in 1750, 10.5 in 1801, 20.8 in 1851, 37.0 in 1901, 48.9 in 1951, 57.4 in 2001, 67 in
/// 2021, a projected 72 in 2050: the censuses and the national projection, rounded), a stand-in.
pub fn people(y: i32) -> f64 {
    let gb = [(1750, 6.5), (1800, 10.5), (1850, 20.8), (1900, 37.0), (1950, 48.9), (2000, 57.4), (2020, 67.0), (2050, 72.0)];
    135_000.0 * loglerp(&gb, y) / 6.5
}

/// The hottest furnace, C: fireclay's 1,600 until the regenerative furnace and basic linings (1856 to
/// 1865), the arc's 2,000 in 1900 and its 3,000 by 2000 (stage 2's steps, laid on years).
pub fn hottest_c(y: i32) -> f64 {
    if y < 1856 { 1600.0 } else if y < 1900 { 1800.0 } else { lerp(&[(1900, 2000.0), (2000, 3000.0)], y) }
}

/// The best engine's efficiency from heat to work: Newcomen's 1 per cent in 1750, Watt's 3 in 1800, 8 in
/// 1850, 15 in 1900, 30 in 1950, 38 in 2000 and on (stage 2's steps, laid on years).
pub fn engine_eff(y: i32) -> f64 {
    lerp(&[(1750, 0.01), (1800, 0.03), (1850, 0.08), (1900, 0.15), (1950, 0.30), (2000, 0.38)], y)
}

/// Know-how in a year: every key of stages 1 and 2 whose year has come, every invention whose year has.
pub fn capability(y: i32, top: &Top) -> Capability {
    let mut keys = std::collections::BTreeSet::new();
    for k in KEYS1.iter().chain(KEYS2.iter()) {
        if k.2 <= y {
            keys.insert(k.0.to_string());
        }
    }
    for k in top.keys_by(y) {
        keys.insert(k);
    }
    Capability { name: y.to_string(), hottest_c: hottest_c(y), engine_eff: engine_eff(y), keys, deepest_m: f64::INFINITY, deepest_well_m: f64::INFINITY,
        deepest_pit_m: f64::INFINITY }
}

/// Know-how in a year with the era's switches: `capability`, with the deepest reach of the year from
/// reach.rs under `p.era.reach` (infinite otherwise). docs/designs/matter-era.md at v0.6.0.
pub fn capability_with(y: i32, top: &Top, era: &crate::era::EraSettings) -> Capability {
    let mut c = capability(y, top);
    crate::era::reach_at(&mut c, Some(y), era);
    c
}

const BASKET_YEARS: [i32; 7] = [1750, 1800, 1850, 1900, 1950, 2000, 2050];

/// Stage 2's basket a head between its eras, and on to 2050 by a stated stand-in (2000's basket with
/// 45 m2 of floor, light 50,000, cloth unchanged, carriage by road 3,200, rail 1,800, sea 9,000, air 40
/// tonne-km): (need, product key, quantity a head a year).
pub fn basket_at(y: i32) -> Vec<(&'static str, &'static str, f64)> {
    let eras: Vec<Vec<(&'static str, &'static str, f64)>> = needs::ERAS.iter().map(|e| needs::basket(e)).collect();
    let n = eras[0].len();
    let mut out = Vec::new();
    for i in 0..n {
        let (need, key, _) = eras[0][i];
        let mut anchors: Vec<(i32, f64)> = (0..6).map(|e| (BASKET_YEARS[e], eras[e][i].2)).collect();
        let v2000 = eras[5][i].2;
        let v2050 = match key {
            "prod:warmth" | "prod:shelter" => 45.0,
            "prod:light" => 50_000.0,
            "prod:carriage:road" => 3_200.0,
            "prod:carriage:rail" => 1_800.0,
            "prod:carriage:sea" => 9_000.0,
            "prod:carriage:air" => 40.0,
            _ => v2000,
        };
        anchors.push((2050, v2050));
        out.push((need, key, lerp(&anchors, y)));
    }
    out
}

/// The top layer's services a head a year, a stand-in growing between round numbers of the right size
/// for a British head (log-linear between them): travel in passenger-km (most on foot in 1750, 12,000 km
/// in 2000), messages carried 100 km, reckoning in thousands of sums (the computer's growth by a
/// thousandfold a decade from 1950 is the stand-in's choice), news, stories and music in hours, and
/// laundry in kilograms washed.
pub fn services_at(y: i32) -> Vec<(&'static str, f64)> {
    // (a service whose stand-in is under a hundredth a head is not asked for yet: moving pictures before 1906)
    let a = |v: [f64; 7]| -> f64 {
        let q = loglerp(&BASKET_YEARS.iter().copied().zip(v).collect::<Vec<_>>(), y);
        if q < 0.01 { 0.0 } else { q }
    };
    vec![
        ("travel", a([280.0, 320.0, 500.0, 1_000.0, 2_500.0, 8_000.0, 8_500.0])),
        ("journey", a([20.0, 30.0, 200.0, 500.0, 1_500.0, 4_000.0, 4_500.0])),
        ("message", a([1.0, 2.0, 10.0, 60.0, 250.0, 3_000.0, 10_000.0])),
        ("reckoning", a([0.3, 0.5, 1.0, 5.0, 100.0, 1e9, 1e11])),
        ("news", a([30.0, 40.0, 100.0, 300.0, 700.0, 500.0, 500.0])),
        ("pictures", a([0.001, 0.001, 0.001, 0.005, 300.0, 1_200.0, 1_200.0])),
        ("laundry", a([50.0, 60.0, 80.0, 120.0, 200.0, 300.0, 300.0])),
    ]
}

/// The region's final demand in a year: people × (the basket + the services), by good.
pub fn demand(m: &Menu, top: &Top, y: i32) -> Vec<f64> {
    let n = people(y);
    let mut d = vec![0.0; m.goods.len()];
    for (_, k, q) in basket_at(y) {
        if let Some(g) = m.good(k) {
            d[g] += q * n;
        }
    }
    for (s, q) in services_at(y) {
        if let Some(g) = top.service(s) {
            d[g] += q * n;
        }
    }
    d
}

/// The town's ground for buildings, m2 a head: a stated stand-in (a town's plots and yards at a few
/// hundred people a hectare), the capacity of `town land`, which stage 2 leaves unbounded.
pub const TOWN_M2_A_HEAD: f64 = 20.0;

/// Each site's capacity in a year: the menu's, and town land by the people.
pub fn caps(m: &Menu, y: i32) -> Vec<Option<f64>> {
    let mut c: Vec<Option<f64>> = m.sites.iter().map(|s| s.cap).collect();
    if let Some(&i) = m.site_index.get("town land") {
        c[i] = Some(TOWN_M2_A_HEAD * people(y));
    }
    c
}

/// Each good's makers and their shares at prices `p` and rents: with `theta` nought, the recursion's
/// chosen row alone; above nought, a logit over every allowed row that makes the good, each weighted
/// exp(-(u - u_min) / (theta u_min)) by its unit cost u (the recursion's: the row's cost less what it
/// takes of the good, over what it gives more than it takes), as the game's own logit within a need
/// spreads a need over its goods. Rows past thirty widths are left out. (row, share, net output: what
/// the row gives of the good less what it takes of it, so that a self-input is solved in closed form).
pub fn shares(m: &Menu, allowed: &[bool], p: &Prices, rent: &[f64], theta: f64) -> Vec<Vec<(usize, f64, f64)>> {
    let ng = m.goods.len();
    let mut out: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); ng];
    if theta <= 0.0 {
        for g in 0..ng {
            if let Some(r) = p.best[g] {
                out[g].push((r, 1.0, m.rows[r].out_of(g) - m.rows[r].in_of(g)));
            }
        }
        return out;
    }
    let mut cand: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); ng];
    for (r, row) in m.rows.iter().enumerate() {
        if !allowed[r] {
            continue;
        }
        let mut c = row.hours();
        let mut ok = true;
        for &(g, q) in &row.ins {
            if !p.p[g].is_finite() {
                ok = false;
                break;
            }
            c += q * p.p[g];
        }
        if !ok {
            continue;
        }
        for &(s, q) in &row.sites {
            c += q * rent.get(s).copied().unwrap_or(0.0);
        }
        for &(g, q) in &row.outs {
            let a = row.in_of(g);
            if q <= a || !p.p[g].is_finite() {
                continue;
            }
            let u = (c - a * p.p[g]) / (q - a);
            if u.is_nan() {
                continue; // a NaN cost is no price, never a free good
            }
            cand[g].push((r, u.max(0.0), q - a));
        }
    }
    for g in 0..ng {
        if cand[g].is_empty() {
            continue;
        }
        let umin = cand[g].iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
        let mu = theta * umin.max(1e-300);
        let mut v: Vec<(usize, f64, f64)> = Vec::new();
        let mut tot = 0.0;
        for &(r, u, q) in &cand[g] {
            let z = (u - umin) / mu;
            if z <= 30.0 {
                let w = (-z).exp();
                tot += w;
                v.push((r, w, q));
            }
        }
        for e in v.iter_mut() {
            e.1 /= tot;
        }
        out[g] = v;
    }
    out
}

/// The quantity side: every row's level that meets the demand, each good made by its makers in their
/// shares, what other rows give of it as a by-product counted first. Jacobi's iteration from nothing;
/// returns the levels, the passes and whether it settled.
pub fn quantities(m: &Menu, sh: &[Vec<(usize, f64, f64)>], demand: &[f64], max_pass: usize) -> (Vec<f64>, usize, bool) {
    let ng = m.goods.len();
    let mut x = vec![0.0; m.rows.len()];
    let mut nx = vec![0.0; m.rows.len()];
    let mut active: Vec<usize> = sh.iter().flat_map(|v| v.iter().map(|e| e.0)).collect();
    active.sort();
    active.dedup();
    let supplies = |r: usize, g: usize| sh[g].iter().any(|e| e.0 == r);
    let mut need = vec![0.0; ng];
    for pass in 0..max_pass {
        need.copy_from_slice(demand);
        for &r in &active {
            let xr = x[r];
            if xr == 0.0 {
                continue;
            }
            let row = &m.rows[r];
            for &(g, q) in &row.ins {
                if !supplies(r, g) {
                    need[g] += xr * q;
                }
            }
            for &(g, q) in &row.outs {
                if !supplies(r, g) {
                    need[g] -= xr * q;
                }
            }
        }
        for &r in &active {
            nx[r] = 0.0;
        }
        for g in 0..ng {
            if need[g] <= 0.0 {
                continue;
            }
            for &(r, s, q) in &sh[g] {
                if q > 0.0 {
                    nx[r] = f64::max(nx[r], s * need[g] / q);
                }
            }
        }
        let mut change: f64 = 0.0;
        let mut big: f64 = 0.0;
        for &r in &active {
            change = change.max((nx[r] - x[r]).abs());
            big = big.max(nx[r].abs());
            x[r] = nx[r];
        }
        if pass > 0 && change <= 1e-12 * big.max(1e-300) {
            return (x, pass + 1, true);
        }
    }
    (x, max_pass, false)
}

/// Each site's use at row levels `x`.
pub fn site_use(m: &Menu, x: &[f64]) -> Vec<f64> {
    let mut u = vec![0.0; m.sites.len()];
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] > 0.0 {
            for &(s, q) in &row.sites {
                u[s] += x[r] * q;
            }
        }
    }
    u
}

/// One year's solve.
#[derive(Clone, Debug)]
pub struct Solve {
    pub year: i32,
    pub cap: Capability,
    pub allowed: Vec<bool>,
    pub demand: Vec<f64>,
    pub p: Prices,
    pub rent: Vec<f64>,
    pub x: Vec<f64>,
    pub caps: Vec<Option<f64>>,
    pub used: Vec<f64>,
    /// rounds of tatonnement, and the worst use against capacity at the end (1 is full)
    pub rounds: usize,
    pub worst: f64,
    /// of all ore mined from deposits with a capacity, the share mined past capacity (kg over kg)
    pub excess_ore: f64,
    /// goods in demand with no price (nothing known can make them)
    pub unmet: Vec<usize>,
    pub passes: usize,
    pub settled: bool,
    pub secs: f64,
    /// the recursion's books (`books_recursion`) and the balance's shortfall (`shortfall`), read on the
    /// menu the year was solved on: with a pass of the era on (plant, hand, tasks) that is the year's
    /// menu, whose rows differ from the menu the run was given, so the books cannot be read afterwards
    /// from that one
    pub books: (f64, f64),
    pub short: f64,
}

/// How a year is solved.
#[derive(Clone, Debug)]
pub struct Opts {
    pub max_rounds: usize,
    /// a site is full within this share of its capacity
    pub tol: f64,
    /// rents to start from (the decade before's)
    pub start_rent: Option<Vec<f64>>,
    /// the logit's width over the rows that make a good, a share of the cheapest's cost (0: the
    /// cheapest alone)
    pub theta: f64,
    /// abroad as a backstop: a deposit's rent may not pass this many times the cost of working a unit of
    /// it (the chosen rows' cost per kg of ore, without rent, the first round it binds in the year); past
    /// that, what is mined beyond its capacity is taken to be bought abroad at that price. Nought: the
    /// region is closed, and a rent may grow without end.
    pub abroad: f64,
    /// the era's switches (docs/designs/matter-era.md at v0.6.0): the year's capability asks them for its reach, and
    /// `run_with` for the passes of the year's menu and the carry. They must be the switches the menu was
    /// built with (`worlds::setup_with`).
    pub era: crate::era::EraSettings,
    /// demand added to the year's own, by good (the carry's new plant and machines): None adds nothing
    pub extra_demand: Option<Vec<f64>>,
}

/// The logit's width the run uses unless told otherwise: a row a tenth dearer than the cheapest makes
/// e^-1 as much of the good (see `shares`). With the cheapest row alone (0) the rents never settle: a
/// site's chain is all in or all out, and the tatonnement swings between them (measured on the
/// design page: a fifth to two thirds of the ore mined past capacity after 150 rounds); at 0.02 they
/// settle in the early decades only; at 0.1 in every decade, in 20 to 150 rounds.
pub const THETA: f64 = 0.1;

impl Default for Opts {
    fn default() -> Opts {
        Opts { max_rounds: 150, tol: 0.01, start_rent: None, theta: THETA, abroad: 0.0, era: crate::era::EraSettings::default(), extra_demand: None }
    }
}

/// The menu with each row's hours scaled by a factor (the Monte Carlo and the knife edges).
pub fn scaled(m: &Menu, f: &[f64]) -> Menu {
    let mut m2 = m.clone();
    if !f.is_empty() {
        for (r, row) in m2.rows.iter_mut().enumerate() {
            row.labour *= f[r];
            row.plant *= f[r];
        }
    }
    m2
}

/// Solve one year: the recursion at the rents, the quantities, the rents moved, again.
pub fn solve_year(m: &Menu, top: &Top, y: i32, o: &Opts) -> Solve {
    let t0 = std::time::Instant::now();
    let cap = capability_with(y, top, &o.era);
    let allowed = m.allowed(&cap);
    let mut dem = demand(m, top, y);
    // warmth's level read from the winter (warmth.rs), on a menu built with p.era.warmth
    if o.era.warmth {
        if let Some(g) = crate::warmth::warmth_good(m) {
            dem[g] = crate::warmth::kdd_a_head(y, &o.era) * people(y);
        }
    }
    if let Some(e) = &o.extra_demand {
        for (d, x) in dem.iter_mut().zip(e) {
            *d += x;
        }
    }
    let caps = caps(m, y);
    let mut rent = o.start_rent.clone().unwrap_or_else(|| vec![0.0; m.sites.len()]);
    rent.resize(m.sites.len(), 0.0);
    let mut rounds = 0;
    let (mut p, mut x, mut used, mut passes, mut settled);
    let mut worst;
    let mut step: Vec<f64> = vec![0.5; m.sites.len()];
    let mut last = vec![0i8; m.sites.len()];
    let mut base = vec![f64::NAN; m.sites.len()];
    loop {
        rounds += 1;
        p = solve::recursion(m, &allowed, Joint::Whole, &rent, 50_000);
        let sh = shares(m, &allowed, &p, &rent, o.theta);
        let q = quantities(m, &sh, &dem, 4000);
        x = q.0;
        passes = q.1;
        settled = q.2;
        used = site_use(m, &x);
        worst = 0.0f64;
        for s in 0..m.sites.len() {
            if let Some(c) = caps[s] {
                if c > 0.0 {
                    worst = worst.max(used[s] / c);
                }
            }
        }
        if let Ok(t) = std::env::var("MATTER_TRACE_SITE") {
            if let Some(&s) = m.site_index.get(&t) {
                eprintln!("  round {rounds}: {t}: use/cap {:.4} rent {:.4e} step {:.3e}", used[s] / caps[s].unwrap_or(f64::NAN), rent[s], step[s]);
            }
        }
        if rounds > o.max_rounds {
            break;
        }
        let mut moved = false;
        let seed_of = |s: usize, x: &[f64], p: &Prices| -> f64 {
            let mut seed = f64::INFINITY;
            for (r, row) in m.rows.iter().enumerate() {
                if x[r] <= 0.0 {
                    continue;
                }
                if let Some(&(_, u)) = row.sites.iter().find(|z| z.0 == s) {
                    let cost = row.hours() + row.ins.iter().map(|&(g, q)| q * if p.p[g].is_finite() { p.p[g] } else { 0.0 }).sum::<f64>();
                    if u > 0.0 {
                        seed = seed.min(cost / u);
                    }
                }
            }
            seed
        };
        // each site's rent moves by its own step, a share of itself: the step grows by a fifth while the
        // site stays on one side of its capacity and halves when it crosses (so that a rent that
        // overshoots comes back by less each time)
        for s in 0..m.sites.len() {
            let Some(c) = caps[s] else { continue };
            if c <= 0.0 {
                continue;
            }
            let ratio = used[s] / c;
            let side: i8 = if ratio > 1.0 + o.tol { 1 } else if ratio < 1.0 - o.tol && rent[s] > 0.0 { -1 } else { 0 };
            if side != 0 && last[s] != 0 && side != last[s] {
                step[s] *= 0.5;
            } else if side != 0 && side == last[s] {
                step[s] = (step[s] * 1.2).min(2.0);
            }
            if side != 0 {
                last[s] = side;
            }
            if side == 1 && o.abroad > 0.0 && m.sites[s].unit == "kg a year" {
                if base[s].is_nan() {
                    base[s] = seed_of(s, &x, &p);
                }
            }
            let ceiling = if o.abroad > 0.0 && base[s].is_finite() && base[s] > 0.0 { o.abroad * base[s] } else { f64::INFINITY };
            if side == 1 && rent[s] >= ceiling {
                // at the ceiling: the rest comes from abroad
                rent[s] = ceiling;
            } else if side == 1 && rent[s] > 0.0 {
                rent[s] = (rent[s] * (1.0 + step[s])).min(ceiling);
                moved = true;
            } else if side == -1 {
                rent[s] /= 1.0 + step[s];
                if rent[s] < 1e-12 {
                    rent[s] = 0.0;
                }
                moved = true;
            } else if side == 1 {
                // a seed for a rent that starts from nothing: a tenth of the cost per unit of site of the
                // cheapest chosen row that uses the site
                let seed = seed_of(s, &x, &p);
                rent[s] = if seed.is_finite() && seed > 0.0 { 0.1 * seed } else { 1e-6 };
                moved = true;
            }
        }
        if !moved {
            break;
        }
        // (the loop goes round once more after the last move, so that prices, levels and rents agree)
    }
    let rounds = rounds.min(o.max_rounds);
    let unmet: Vec<usize> = (0..m.goods.len()).filter(|&g| dem[g] > 0.0 && !p.p[g].is_finite()).collect();
    let (mut over, mut all) = (0.0, 0.0);
    for s in 0..m.sites.len() {
        if let Some(c) = caps[s] {
            if m.sites[s].unit == "kg a year" {
                over += (used[s] - c).max(0.0);
                all += used[s];
            }
        }
    }
    let excess_ore = if all > 0.0 { over / all } else { 0.0 };
    let books = books_recursion(m, &allowed, &p, &rent);
    let short = shortfall(m, &x, &dem);
    Solve { year: y, cap, allowed, demand: dem, p, rent, x, caps, used, rounds, worst, excess_ore, unmet, passes, settled, secs: t0.elapsed().as_secs_f64(), books, short }
}

/// The run: every decade, each starting from the decade before's rents. The era's reach is read through
/// `o.era`; its passes of the year's menu and its carry need the world's data and `run_with`.
pub fn run(m: &Menu, top: &Top, o: &Opts) -> Vec<Solve> {
    assert!(!o.era.needs_world(), "the era's passes (p.era.hand, tasks or plant) need the world's data: call history::run_with");
    let mut out: Vec<Solve> = Vec::new();
    for y in decades() {
        let mut oo = o.clone();
        if let Some(prev) = out.last() {
            oo.start_rent = Some(prev.rent.clone());
        }
        out.push(solve_year(m, top, y, &oo));
    }
    out
}

/// The run with the era's switches (docs/designs/matter-era.md at v0.6.0): every decade solves the year's menu,
/// `era::menu_at` of `m` given the decade before's prices, rents and activities, with the carry's extra
/// demand added to the year's own; after the year the carry is told what the year did. The run's first
/// decade takes for its decade before the same year solved with every switch off. With every pass and
/// the carry asleep (`EraSettings::needs_world`) this is `run`, and the menu is used as it is, never copied.
/// `d` and `pr` are the world's data and the menu's principles (`worlds::Setup`'s), which the passes read.
pub fn run_with(m: &Menu, top: &Top, d: &crate::Data, pr: &Principles, o: &Opts) -> Vec<Solve> {
    if !o.era.needs_world() {
        return run(m, top, o);
    }
    use crate::era::{self, Before, Carry, EraCtx};
    assert!(pr.settings.era.builds_as(&o.era), "the run's era switches differ from those the menu was built with (worlds::setup_with)");
    let mut out: Vec<Solve> = Vec::new();
    let mut carry = Carry::default();
    for y in decades() {
        let cap = capability_with(y, top, &o.era);
        let before = match out.last() {
            Some(prev) => Before::from_solve(prev),
            None => {
                // the run's first decade: the same year solved with every switch off stands for the decade before
                let off = Opts { era: era::EraSettings { r: o.era.r, ..era::EraSettings::default() }, extra_demand: None, ..o.clone() };
                Before::from_solve(&solve_year(m, top, y, &off))
            }
        };
        let snap = carry.clone();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d, pr, s: &o.era, before: &before, carry: &snap };
        let ym = era::menu_at(m, &cx);
        let mut oo = o.clone();
        if let Some(prev) = out.last() {
            oo.start_rent = Some(prev.rent.clone());
        }
        if let Some(extra) = carry.extra_demand(&cx, &ym) {
            let mut e = o.extra_demand.clone().unwrap_or_else(|| vec![0.0; ym.goods.len()]);
            for (a, b) in e.iter_mut().zip(&extra) {
                *a += b;
            }
            oo.extra_demand = Some(e);
        }
        let s = solve_year(&ym, top, y, &oo);
        carry.after_year(&cx, &ym, &s);
        out.push(s);
    }
    out
}

// ---------------------------------------------------------------- reading a solve

/// The families materials are counted in, with their colours for the stacked picture.
pub const FAMILIES: [(&str, [u8; 3]); 12] = [
    ("timber", [150, 110, 60]),
    ("stone and brick", [196, 110, 80]),
    ("lime, cement, concrete", [170, 170, 160]),
    ("iron", [90, 90, 100]),
    ("steel", [70, 110, 170]),
    ("copper and its alloys", [200, 120, 40]),
    ("aluminium", [180, 200, 220]),
    ("other metals", [120, 60, 140]),
    ("glass and pottery", [120, 200, 170]),
    ("fibre, leather, paper", [210, 190, 120]),
    ("plastics and rubber", [60, 180, 200]),
    ("other", [200, 200, 200]),
];

/// A material's family for the run's counts.
pub fn family_of(key: &str, fam: &str) -> &'static str {
    let k = key.strip_prefix("wire_").unwrap_or(key);
    match k {
        "cast_iron" | "wrought_iron" | "iron" => "iron",
        "copper" | "brass" | "bronze" => "copper and its alloys",
        "aluminium" | "duralumin" => "aluminium",
        _ if k.starts_with("steel_") || k == "stainless" || k == "tool_steel" || k == "hss" => "steel",
        _ => match fam {
            "wood" => "timber",
            "masonry" | "ceramic" if k != "porcelain" && k != "fired_clay" => "stone and brick",
            "ceramic" | "glass" => "glass and pottery",
            "binder" | "concrete" => "lime, cement, concrete",
            "metal" | "magnet" => "other metals",
            "fibre" | "leather" | "paper" => "fibre, leather, paper",
            "plastic" | "rubber" => "plastics and rubber",
            _ => "other",
        },
    }
}

/// Materials built in, kg a year, by material: what rows that are not themselves a material's making
/// take of each material (so that bricks inside brickwork are counted once, as brickwork).
pub fn materials_used(m: &Menu, pr: &Principles, x: &[f64]) -> BTreeMap<String, f64> {
    let mut is_mat = vec![false; m.goods.len()];
    for mt in &pr.mats {
        is_mat[mt.good] = true;
    }
    let mut out = BTreeMap::new();
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 || is_mat[row.main] {
            continue;
        }
        for &(g, q) in &row.ins {
            if let Some(&mi) = pr.mat_of_good.get(&g) {
                *out.entry(pr.mats[mi].key.clone()).or_insert(0.0) += x[r] * q;
            }
        }
    }
    out
}

/// The same by family, kg a year.
pub fn families_used(pr: &Principles, used: &BTreeMap<String, f64>) -> Vec<(&'static str, f64)> {
    let mut v: Vec<(&'static str, f64)> = FAMILIES.iter().map(|f| (f.0, 0.0)).collect();
    for (k, q) in used {
        let fam = pr.mat(k).map(|m| m.family.clone()).unwrap_or_default();
        let f = family_of(k, &fam);
        if let Some(e) = v.iter_mut().find(|e| e.0 == f) {
            e.1 += q;
        }
    }
    v
}

/// Energy at its first conversion, MJ a year, by source: heat from burning each kind of fuel (the
/// furnace rows' heat out), work from men, horses, water and wind, electricity from the top layer's
/// stations that burn nothing (nuclear at three times its electricity, the heat it took; water, wind
/// and sun as the electricity itself).
pub fn energy_by_source(m: &Menu, p: &Prices, x: &[f64]) -> BTreeMap<&'static str, f64> {
    let mut out = BTreeMap::new();
    let carbon = m.good("el:C");
    let carbon_from_wood = carbon.and_then(|c| p.best[c]).map(|r| m.rows[r].class == "charcoal").unwrap_or(false);
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        // a hearth (warmth.rs, under p.era.warmth) is counted as the heat it gives the room or the pot, its source from
        // the list its maker writes; an electric fire's or cooker's electricity is counted where it was made
        if row.class == "hearth" {
            if let Some(s) = crate::warmth::source(&row.name).filter(|s| *s != "electricity") {
                *out.entry(s).or_insert(0.0) += row.outs.iter().map(|o| o.1).sum::<f64>() * x[r];
            }
            continue;
        }
        let out_e: f64 = row.outs.iter().filter(|o| m.goods[o.0].is_energy()).map(|o| o.1).sum::<f64>() * x[r];
        if out_e <= 0.0 {
            continue;
        }
        let src: Option<&'static str> = if row.class == "furnace" && row.name.starts_with("burn ") {
            let fuel = row.ins.iter().find(|i| !m.goods[i.0].is_free()).map(|i| m.goods[i.0].name.to_lowercase()).unwrap_or_default();
            Some(if fuel.contains("coal") || fuel.contains("anthracite") || fuel.contains("lignite") || fuel.contains("coke") || fuel.contains("kerogen") {
                "coal"
            } else if fuel.contains("wood") || fuel.contains("peat") || fuel.contains("tallow") || fuel.contains("oil (whale") {
                "wood and peat"
            } else if fuel == "carbon" || fuel.starts_with("c ") {
                if carbon_from_wood { "wood and peat" } else { "coal" }
            } else if fuel.contains("ch4") || fuel.contains("methane") || fuel.contains("gas") || fuel.contains("c3h8") {
                "gas"
            } else if fuel.contains("c8h18") || fuel.contains("c12h26") || fuel.contains("c16h34") || fuel.contains("c30h62") || fuel.contains("oil") {
                "oil"
            } else if fuel.contains("hydrogen") || fuel == "h" {
                "hydrogen"
            } else {
                "other fuel"
            })
        } else if row.class == "work" {
            Some(work_source(&row.name).unwrap_or("other"))
        } else if row.class == "water" {
            Some("water")
        } else if row.class == "wind" {
            Some("wind")
        } else if row.class == "way" {
            let n = row.name.as_str();
            if n.contains("nuclear") {
                Some("nuclear")
            } else if n.contains("solar") {
                Some("sun")
            } else if n.contains("wind") {
                Some("wind")
            } else if n.contains("hydroelectric") {
                Some("water")
            } else {
                None
            }
        } else {
            None
        };
        if let Some(s) = src {
            let f = if s == "nuclear" { 3.0 } else { 1.0 };
            *out.entry(s).or_insert(0.0) += out_e * f;
        }
    }
    out
}

/// The source a row of work or draught is counted as, from the list its maker writes it under
/// (`rules::SHAFT_MAKERS`, `draught::MAKERS`), by its whole name: None for a name no maker lists (counted as
/// "other"; tests/mended.rs holds that no row of the menu is one).
pub fn work_source(name: &str) -> Option<&'static str> {
    crate::rules::SHAFT_MAKERS.iter().chain(crate::draught::MAKERS.iter()).find(|m| m.0 == name).map(|m| m.1)
}

// ---------------------------------------------------------------- fuel at its heating value, and energy as history counts it
//
// docs/designs/matter-energy-count.md at v0.6.0. `energy_by_source` above counts energy at its first conversion: what each furnace
// delivers as heat. History counts every carrier at its energy content, and counts primary energy: the coal consumed whatever
// its use, the firewood (charcoal's wood among it, never the charcoal), the food people eat and the feed working animals eat, the
// water in the mill race, electricity from water, wind, sun and the atom (Warde 2007, pp. 17-18, 22, 55, 58, 62; the EIA's table of
// 1635 to 1945, pp. 2-3; the energy rulers of data/rulers.toml say what was read). What follows counts both ways from one
// decade's activities: the fuel burnt, row by row, at its heating value (`fuel_by_source`), and the fuel drawn from nature with
// food, fodder, water, wind and primary electricity (`energy_as_history`), which is what the rulers are set against.

/// A good's heating value, MJ a kilogram: `energy::burn`'s lower value, from the good's heat of combustion where the compound
/// tables give one (`energy::lhv_thermo`) and from Dulong's formula on its atoms otherwise, as `rules::furnace_rows` reckons it
/// for the furnaces (tests/energy_count.rs holds the two equal on every furnace).
pub fn heating_value(d: &Data, m: &Menu, g: usize) -> f64 {
    use crate::menu::{Form, Kind};
    use crate::thermo::Sp;
    let lhv_t = match &m.goods[g].kind {
        Kind::Compound(ci) => crate::energy::lhv_thermo(d, Sp::C(*ci)),
        Kind::Mix(c) if c.len() == 1 && c[0].1 == Form::Metal => crate::energy::lhv_thermo(d, Sp::E(c[0].0)),
        Kind::Mix(c) if c.len() == 1 => d.cp.canonical(c[0].0, c[0].1.role()).and_then(|ci| crate::energy::lhv_thermo(d, Sp::C(ci))),
        _ => None,
    };
    crate::energy::burn(d, &m.goods[g].atoms, lhv_t).lhv
}

/// The source a fuel is counted as, by a part of its good's name (as `energy_by_source` names the furnaces' fuels, with ethane,
/// propane and beeswax named too): coal (the coals, coke, kerogen), wood and peat (with tallow, beeswax and whale oil, the fuels of
/// the old lamps), carbon as the chosen maker of carbon says (`carbon_from_wood`), gas, oil, hydrogen, or other fuel.
pub fn fuel_source(name: &str, carbon_from_wood: bool) -> &'static str {
    let fuel = name.to_lowercase();
    if fuel.contains("coal") || fuel.contains("anthracite") || fuel.contains("lignite") || fuel.contains("coke") || fuel.contains("kerogen") {
        "coal"
    } else if fuel.contains("wood") || fuel.contains("peat") || fuel.contains("tallow") || fuel.contains("beeswax") || fuel.contains("oil (whale") || fuel == "whale oil" {
        "wood and peat"
    } else if fuel == "carbon" || fuel.starts_with("c ") || fuel.starts_with("charcoal") {
        if carbon_from_wood || fuel.starts_with("charcoal") { "wood and peat" } else { "coal" }
    } else if fuel.contains("ch4") || fuel.contains("methane") || fuel.contains("gas") || fuel.contains("c3h8") || fuel.contains("ethane") || fuel.contains("propane")
        || fuel == "c2h6"
    {
        "gas"
    } else if fuel.contains("c8h18") || fuel.contains("c12h26") || fuel.contains("c16h34") || fuel.contains("c30h62") || fuel.contains("oil") {
        "oil"
    } else if fuel.contains("hydrogen") || fuel == "h" {
        "hydrogen"
    } else {
        "other fuel"
    }
}

/// The goods burnt as fuel: whatever a furnace's `burn ...` row burns (`rules::is_fuel`'s goods: wood, peat, the coals, kerogen,
/// crude oil, the gases and the light hydrocarbons, carbon, hydrogen, CO), the fuel of a lamp's flame (tallow, beeswax, whale oil,
/// paraffin, gas: the first input of a row of class `light` that is not electricity), and the lumps of charcoal and coke the
/// blast furnace takes (what a row of class `fuel` makes).
pub fn fuel_goods(m: &Menu) -> Vec<bool> {
    let mut f = vec![false; m.goods.len()];
    for r in &m.rows {
        if r.class == "furnace" && r.name.starts_with("burn ") {
            if let Some(i) = r.ins.iter().find(|i| !m.goods[i.0].is_free()) {
                f[i.0] = true;
            }
        } else if r.class == "light" {
            if let Some(i) = r.ins.first().filter(|i| !m.goods[i.0].is_energy()) {
                f[i.0] = true;
            }
        } else if r.class == "fuel" {
            for o in &r.outs {
                f[o.0] = true;
            }
        }
    }
    f
}

/// The primary fuels, drawn from nature: the fuel minerals (minerals.csv's organic minerals and fuel gases: wood, peat, the
/// coals, kerogen, crude oil, methane, ethane, propane). Tallow, beeswax and whale oil come from animals and are left out as Warde
/// leaves out lamp oil and candle wax (p. 21); hydrogen by electrolysis is made from electricity, carbon from graphite from a
/// mineral no one burns.
pub fn primary_fuels(d: &Data, m: &Menu) -> Vec<bool> {
    m.goods.iter().map(|g| matches!(g.kind, crate::menu::Kind::Mineral(i) if d.mins.list[i].is_fuel())).collect()
}

/// Each good's key, by index.
pub fn good_keys(m: &Menu) -> Vec<String> {
    let mut k = vec![String::new(); m.goods.len()];
    for (s, &i) in &m.index {
        k[i] = s.clone();
    }
    k
}

/// The kind of row that burns the fuel it takes, by maker, or None for a row that does not burn one: the furnaces' `burn ...`
/// rows ("furnaces"); the lamps' flames ("lamps", `machines::write_light`); the internal combustion engines ("engines", the rows
/// that make `prod:work:ic`); carriage that takes a fuel (the aeroplanes, "carriage"); and the top layer's ways that give
/// carriage, travel, a journey or electricity from a fuel (the motor bus and the cars, the airliners, the diesel lorry, the
/// container ship, the combined-cycle gas station: "ways"). A later maker of rows that burn joins its list here. `key` is the
/// row's main good's key (`good_keys`).
pub fn burner(m: &Menu, r: usize, key: &str) -> Option<&'static str> {
    let row = &m.rows[r];
    match row.class {
        "furnace" if row.name.starts_with("burn ") => Some("furnaces"),
        "hearth" if crate::warmth::source(&row.name).is_some() => Some("hearths"),
        "light" if row.ins.first().is_some_and(|i| !m.goods[i.0].is_energy()) => Some("lamps"),
        "engine" if key == "prod:work:ic" => Some("engines"),
        "carriage" => Some("carriage"),
        "way" if key.starts_with("prod:carriage:") || key == "prod:svc:travel" || key == "prod:svc:journey" || key == "electricity" => Some("ways"),
        _ => None,
    }
}

/// What a row that takes a fuel and neither burns it nor makes a fuel of it makes of it, by its class: None for a class no list
/// names (tests/energy_count.rs holds that no row on Earth's menu is one). Most is carbon or hydrogen taken to reduce an ore or an
/// oxide; the blast furnace burns the part of its charcoal or coke beyond the iron's own carbon, and is counted here whole.
pub fn material_use(class: &str, key: &str) -> Option<&'static str> {
    Some(match class {
        "smelt" | "reduce" | "distil" | "chlorinate" | "electrolysis" | "hydrogen" => "reducing ores and oxides",
        "material" => "materials (iron, steel, plastics, carbon block, silicon)",
        "salts" | "soda" | "cyanide" | "ammonia" | "explosive" | "cloth" => "chemicals, dyes and explosives",
        "light" => "electric lamps' filaments",
        "road" => "tar for roads",
        "invention" => "inventions' making",
        "way" if key == "prod:svc:laundry" => "soap for laundry",
        "coal preparation" => "coal lost in the refuse of its preparation",
        _ => return None,
    })
}

/// Fuel at its heating value in one decade, MJ a year (`fuel_by_source`).
#[derive(Clone, Debug, Default)]
pub struct FuelCount {
    /// burnt, by source (`fuel_source`)
    pub burnt: BTreeMap<&'static str, f64>,
    /// burnt, by kind of row (`burner`)
    pub burnt_by_kind: BTreeMap<&'static str, f64>,
    /// taken as a material, by what it is taken for (`material_use`) and the fuel's source
    pub material: BTreeMap<String, f64>,
    /// taken and given by rows that make a fuel of a fuel (charcoal, coke, the refinery, purifying the gases, water gas)
    pub converted_in: f64,
    pub converted_out: f64,
    /// the primary fuels drawn from nature (`primary_fuels`), by source
    pub drawn: BTreeMap<&'static str, f64>,
    /// fuel made by rows that take no fuel, of goods that are not primary fuels (tallow, beeswax, whale oil, hydrogen by
    /// electrolysis, carbon from graphite), by good
    pub made_otherwise: BTreeMap<String, f64>,
    /// fuel made less fuel taken by rows, at the heating value: what final demand takes, or the decade's balance leaves short
    /// or long. So drawn + made otherwise = burnt + material + lost in conversion + left + unnamed, by construction.
    pub left: f64,
    /// taken by rows no list names (`material_use` None): zero where the count is whole
    pub unnamed: f64,
}

impl FuelCount {
    pub fn burnt_total(&self) -> f64 {
        self.burnt.values().sum()
    }
    pub fn drawn_total(&self) -> f64 {
        self.drawn.values().sum()
    }
    pub fn material_total(&self) -> f64 {
        self.material.values().sum()
    }
    /// Lost in making a fuel of a fuel: what the converting rows take less what they give, at the heating values.
    pub fn lost_in_conversion(&self) -> f64 {
        self.converted_in - self.converted_out
    }
}

/// Fuel at its heating value (`heating_value`) in one decade, MJ a year: each row's activity times what it takes of each fuel
/// good, counted as burnt where the row burns it (`burner`), as converted where the row makes a fuel of it, and as a material
/// otherwise (`material_use`); and the primary fuels as the rows that take no fuel make them. Fuels are named by a part of their
/// good's name (`fuel_source`), carbon as wood's where the chosen maker of carbon is the charcoal kiln. `d` gives the elements a
/// heating value needs. Read on the menu as built, as `energy_by_source` is: with a pass of the year's menu on, the year's
/// inputs differ a little.
pub fn fuel_by_source(m: &Menu, d: &Data, p: &Prices, x: &[f64]) -> FuelCount {
    let fuel = fuel_goods(m);
    let primary = primary_fuels(d, m);
    let keys = good_keys(m);
    let carbon_from_wood = m.good("el:C").and_then(|c| p.best[c]).map(|r| m.rows[r].class == "charcoal").unwrap_or(false);
    let lhv: Vec<f64> = (0..m.goods.len()).map(|g| if fuel[g] || primary[g] { heating_value(d, m, g) } else { 0.0 }).collect();
    let src = |g: usize| fuel_source(&m.goods[g].name, carbon_from_wood);
    let mut out = FuelCount::default();
    let mut net = vec![0.0; m.goods.len()];
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        let takes = row.ins.iter().any(|i| fuel[i.0] || primary[i.0]);
        let makes = row.outs.iter().any(|o| fuel[o.0] || primary[o.0]);
        for &(g, q) in &row.outs {
            if !(fuel[g] || primary[g]) {
                continue;
            }
            let mj = q * x[r] * lhv[g];
            net[g] += mj;
            if takes {
                out.converted_out += mj;
            } else if primary[g] {
                *out.drawn.entry(src(g)).or_insert(0.0) += mj;
            } else {
                *out.made_otherwise.entry(m.goods[g].name.clone()).or_insert(0.0) += mj;
            }
        }
        if !takes {
            continue;
        }
        let burns = burner(m, r, &keys[row.main]);
        for &(g, q) in &row.ins {
            if !(fuel[g] || primary[g]) {
                continue;
            }
            let mj = q * x[r] * lhv[g];
            net[g] -= mj;
            if let Some(k) = burns {
                // a hearth's fuel is named by the list its maker writes (warmth.rs), never by a part of its name
                let s = if k == "hearths" { crate::warmth::source(&row.name).unwrap_or("other fuel") } else { src(g) };
                *out.burnt.entry(s).or_insert(0.0) += mj;
                *out.burnt_by_kind.entry(k).or_insert(0.0) += mj;
            } else if makes || row.class == "fuel" {
                out.converted_in += mj;
            } else if let Some(u) = material_use(row.class, &keys[row.main]) {
                *out.material.entry(format!("{u}: {}", src(g))).or_insert(0.0) += mj;
            } else {
                out.unnamed += mj;
            }
        }
    }
    out.left = net.iter().sum();
    out
}

/// Meadow hay's gross energy, Cals (kcal) a kilogram: H. P. Armsby, The Nutrition of Farm Animals (1917), Table 25, p. 228
/// (timothy 4,518, mixed 4,393). The table does not say whether its kilogram is of dry matter or of hay as fed: it is taken here
/// as matter's kilogram of hay as made (data/draught.toml).
pub const HAY_KCAL_KG: f64 = 4433.0;
/// A Mcal in MJ, and matter's wheat a kilogram in Mcal (living.rs's `write_food`: "3.4 Mcal a kilogram of wheat"; draught.toml:
/// matter's wheat stands for the horse's oats).
pub const MCAL_MJ: f64 = 4.184;
pub const GRAIN_MCAL_KG: f64 = 3.4;

/// Food and fodder in one decade: the food made for people (its unit is the Mcal), MJ; the horses' grain at matter's wheat's heat,
/// MJ; and their hay, kg a year (the horse's draught and the horse gin, their keep from data/draught.toml).
pub fn food_and_fodder(m: &Menu, x: &[f64]) -> (f64, f64, f64) {
    use crate::draught;
    let foods: Vec<usize> = ["prod:food:cereal", "prod:food:animal", "prod:food:kept"].iter().filter_map(|k| m.good(k)).collect();
    let mut food_mcal = 0.0;
    let (mut grain, mut hay) = (0.0, 0.0);
    let t = draught::table();
    let (_, _, _, g_d, h_d) = draught::horse(&t.horse_draught);
    let (_, _, _, oats_share) = draught::fed(&t.horse_draught);
    let k = 1.0 / (1.0 - oats_share);
    let (_, _, _, g_g, h_g) = draught::horse(&t.horse_gin);
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        for &(g, q) in &row.outs {
            if foods.contains(&g) {
                food_mcal += q * x[r];
            }
        }
        if row.name == draught::HORSE_DRAUGHT.0 {
            grain += x[r] * g_d * k;
            hay += x[r] * h_d * k;
        } else if row.name == crate::rules::HORSE_GIN.0 {
            grain += x[r] * g_g;
            hay += x[r] * h_g;
        }
    }
    (food_mcal * MCAL_MJ, grain * GRAIN_MCAL_KG * MCAL_MJ, hay)
}

/// Energy as history counts it in one decade (`energy_as_history`).
#[derive(Clone, Debug, Default)]
pub struct HistoryCount {
    /// MJ a year by carrier: coal, wood and peat, oil, gas (the primary fuels drawn, at their heating value), food, fodder
    /// (the horses' grain and hay at their heat), water and wind (what falls on the wheels and turbines and blows through the
    /// sails, the input), primary electricity (water's, wind's and the sun's as the electricity, the atom's at three times it)
    pub parts: BTreeMap<&'static str, f64>,
    /// the horses' hay, kg a year (in `parts`' fodder at `HAY_KCAL_KG`)
    pub hay_kg: f64,
    pub fuel: FuelCount,
}

impl HistoryCount {
    pub fn total(&self) -> f64 {
        self.parts.values().sum()
    }
}

/// Energy as history counts it (Warde 2007's carriers, data/rulers.toml's `energy_gj_ew`): primary energy at its energy content,
/// never muscle's work, since the food and fodder behind it are counted. The fuels are the primary fuels drawn (`fuel_by_source`'s
/// `drawn`), so coal taken for coke or iron and wood made into charcoal are counted once, as drawn. Water and wind are the input of
/// the shaft makers that `work_source` names water or wind (the fall's tonne-metres and the sails' square metres times their
/// energy, `energy::hydro_mj_per_unit` and `energy::wind_mj_per_m2_year`), and the top layer's stations that burn nothing are
/// primary electricity as `energy_by_source` counts them.
pub fn energy_as_history(m: &Menu, d: &Data, p: &Prices, x: &[f64]) -> HistoryCount {
    let fuel = fuel_by_source(m, d, p, x);
    let mut parts: BTreeMap<&'static str, f64> = BTreeMap::new();
    for k in ["coal", "wood and peat", "oil", "gas"] {
        parts.insert(k, fuel.drawn.get(k).copied().unwrap_or(0.0));
    }
    let (food, grain, hay) = food_and_fodder(m, x);
    parts.insert("food", food);
    parts.insert("fodder", grain + hay * HAY_KCAL_KG / 1000.0 * MCAL_MJ);
    let (mut water, mut wind, mut elec) = (0.0, 0.0, 0.0);
    let (fall, air) = (m.site_index.get("falling water").copied(), m.site_index.get("wind").copied());
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        let on = |s: Option<usize>| -> f64 { s.map(|s| row.sites.iter().filter(|q| q.0 == s).map(|q| q.1).sum::<f64>()).unwrap_or(0.0) * x[r] };
        if row.class == "work" {
            match work_source(&row.name) {
                Some("water") => water += on(fall) * crate::energy::hydro_mj_per_unit(d),
                Some("wind") => wind += on(air) * crate::energy::wind_mj_per_m2_year(d),
                _ => {}
            }
        } else if row.class == "way" {
            let n = row.name.as_str();
            let out_e: f64 = row.outs.iter().filter(|o| m.goods[o.0].is_energy()).map(|o| o.1).sum::<f64>() * x[r];
            if n.contains("nuclear") {
                elec += 3.0 * out_e;
            } else if n.contains("solar") || n.contains("wind") || n.contains("hydroelectric") {
                elec += out_e;
            }
        }
    }
    parts.insert("water", water);
    parts.insert("wind", wind);
    parts.insert("primary electricity", elec);
    HistoryCount { parts, hay_kg: hay, fuel }
}

/// The products whose material the run reads each decade: (key, what it is).
pub const MATRIX: [(&str, &str); 24] = [
    ("prod:column:10", "a column 10 m"),
    ("prod:beam:6:12", "a floor beam 6 m"),
    ("prod:beam:30:12", "a girder 30 m"),
    ("prod:bridge:100:arch", "an arch bridge 100 m"),
    ("prod:viaduct:30", "a viaduct 30 m"),
    ("prod:envelope", "an outer wall"),
    ("prod:floor", "a floor"),
    ("prod:warmth", "warmth"),
    ("prod:line:house", "house wiring"),
    ("prod:line:grid", "a grid line"),
    ("prod:boiler:1", "a boiler"),
    ("prod:pipe:water_main", "a water main"),
    ("prod:edge:wood", "an axe's edge"),
    ("prod:implement", "an implement"),
    ("prod:machining:medium", "a lathe's tool"),
    ("prod:track:18", "rails"),
    ("prod:ship:80:sail", "a sailing ship's hull"),
    ("prod:ship:80:steam", "a steamer's hull"),
    ("prod:carriage:road", "a road vehicle"),
    ("prod:carriage:rail", "a railway wagon"),
    ("prod:clothing", "clothing"),
    ("prod:cloth", "cloth"),
    ("prod:tableware", "the table"),
    ("prod:wares", "wares"),
];

/// The chosen row's name for a good (the way a service is met, the source of electricity).
pub fn chosen(m: &Menu, p: &Prices, key: &str) -> String {
    m.good(key).and_then(|g| p.best[g]).map(|r| m.rows[r].name.clone()).unwrap_or_else(|| "-".into())
}

/// Each need's full-chain hours a head a year at a solve's prices: stage 2's needs and the services.
pub fn need_hours(m: &Menu, top: &Top, p: &Prices, y: i32) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = needs::NEEDS.iter().map(|n| (n.to_string(), 0.0)).collect();
    for (need, k, q) in basket_at(y) {
        if q <= 0.0 {
            continue;
        }
        let v = m.good(k).map(|g| p.p[g]).unwrap_or(f64::INFINITY) * q;
        if let Some(e) = out.iter_mut().find(|e| e.0 == need) {
            e.1 += v;
        }
    }
    for (s, q) in services_at(y) {
        let v = if q > 0.0 { top.service(s).map(|g| p.p[g]).unwrap_or(f64::INFINITY) * q } else { 0.0 };
        out.push((s.to_string(), v));
    }
    out
}

/// `need_hours` with the era's switches: under `p.era.warmth`, on a menu built with it, warmth's line is its price times
/// `warmth::kdd_a_head`, the demand `solve_year` lays on it; otherwise `need_hours` itself.
pub fn need_hours_with(m: &Menu, top: &Top, p: &Prices, y: i32, era: &crate::era::EraSettings) -> Vec<(String, f64)> {
    let mut out = need_hours(m, top, p, y);
    if era.warmth {
        if let Some(g) = crate::warmth::warmth_good(m) {
            if let Some(e) = out.iter_mut().find(|e| e.0 == "warmth") {
                e.1 = p.p[g] * crate::warmth::kdd_a_head(y, era);
            }
        }
    }
    out
}

/// History's rulers, set beside the run (never targets): the lines of `data/rulers.toml` whose status is
/// read, each with its region, definition and sources (src/rulers.rs; docs/designs/matter-rulers.md at v0.6.0).
/// Estimated and unchecked lines are left out; the lines of working time are among those returned and
/// name no measure.
pub fn rulers() -> Vec<crate::rulers::Ruler> {
    crate::rulers::table().read().into_iter().cloned().collect()
}

// ---------------------------------------------------------------- pictures

/// A stacked chart of shares by year: each series a share of the year's total, drawn as bands.
pub fn stacked(path: &std::path::Path, title: &str, years: &[i32], series: &[(String, [u8; 3], Vec<f64>)], note: &str) {
    let (w, h) = (1100usize, 620usize);
    let (l, r, t, b) = (70i64, 250i64, 60i64, 60i64);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, title, 2, [0, 0, 0]);
    img.text(10, 34, note, 1, [90, 90, 90]);
    let (pw, ph) = (w as i64 - l - r, h as i64 - t - b);
    let n = years.len();
    let colw = pw as f64 / n as f64;
    for (j, &y) in years.iter().enumerate() {
        let tot: f64 = series.iter().map(|s| s.2[j].max(0.0)).sum();
        let mut acc = 0.0;
        let x0 = l + (j as f64 * colw) as i64;
        let x1 = l + ((j + 1) as f64 * colw) as i64 - 1;
        if tot > 0.0 {
            for s in series {
                let v = s.2[j].max(0.0) / tot;
                let y0 = t + ph - ((acc + v) * ph as f64) as i64;
                let y1 = t + ph - (acc * ph as f64) as i64;
                img.rect(x0, y0, x1, y1, s.1);
                acc += v;
            }
        }
        if y % 50 == 0 {
            img.text(x0 as usize, (t + ph + 8) as usize, &y.to_string(), 1, [0, 0, 0]);
        }
    }
    img.frame(l, t, l + pw, t + ph, [0, 0, 0]);
    for k in 0..=4 {
        let y = t + ph - (k as f64 / 4.0 * ph as f64) as i64;
        img.line(l - 5, y, l, y, [0, 0, 0]);
        img.text(20, y as usize - 4, &format!("{}%", k * 25), 1, [0, 0, 0]);
    }
    for (i, s) in series.iter().enumerate() {
        let ly = (t + 6 + 20 * i as i64) as usize;
        img.rect(l + pw + 15, ly as i64, l + pw + 35, ly as i64 + 10, s.1);
        img.text((l + pw + 42) as usize, ly + 1, &s.0, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

/// A chart of lines against x (log scales optional), its legend at the right.
#[allow(clippy::too_many_arguments)]
pub fn lines(path: &std::path::Path, title: &str, xl: &str, yl: &str, series: &[(String, Vec<(f64, f64)>)], logx: bool, logy: bool, note: &str) {
    let (w, h) = (1100usize, 640usize);
    let (l, r, t, bm) = (90i64, 270i64, 60i64, 60i64);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, title, 2, [0, 0, 0]);
    img.text(10, 34, note, 1, [90, 90, 90]);
    let ok = |p: &(f64, f64)| p.0.is_finite() && p.1.is_finite() && (!logx || p.0 > 0.0) && (!logy || p.1 > 0.0);
    let pts: Vec<(f64, f64)> = series.iter().flat_map(|s| s.1.iter().copied()).filter(ok).collect();
    if pts.is_empty() {
        img.save(path).ok();
        return;
    }
    let tx = |x: f64| if logx { x.log10() } else { x };
    let ty = |y: f64| if logy { y.log10() } else { y };
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in &pts {
        x0 = x0.min(tx(p.0));
        x1 = x1.max(tx(p.0));
        y0 = y0.min(ty(p.1));
        y1 = y1.max(ty(p.1));
    }
    if logy {
        y0 = y0.floor();
        y1 = y1.ceil();
    } else {
        y0 = y0.min(0.0);
        y1 = if y1 > 0.0 { y1 * 1.05 } else { 1.0 };
    }
    if logx {
        x0 = x0.floor();
        x1 = x1.ceil();
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    if y1 <= y0 {
        y1 = y0 + 1.0;
    }
    let (pw, ph) = (w as i64 - l - r, h as i64 - t - bm);
    let px = |x: f64| l + ((tx(x) - x0) / (x1 - x0) * pw as f64) as i64;
    let py = |y: f64| t + ph - ((ty(y) - y0) / (y1 - y0) * ph as f64) as i64;
    img.frame(l, t, l + pw, t + ph, [0, 0, 0]);
    let ticks = |a: f64, b: f64, log: bool| -> Vec<f64> {
        if log { (a as i64..=b as i64).map(|e| 10f64.powi(e as i32)).collect() } else { (0..=5).map(|i| a + (b - a) * i as f64 / 5.0).collect() }
    };
    let short = |v: f64| -> String {
        if v.abs() >= 1e5 || (v.abs() < 1e-2 && v != 0.0) { format!("{v:.0e}") } else if v == v.round() { format!("{v:.0}") } else { format!("{v:.2}") }
    };
    for v in ticks(x0, x1, logx) {
        let x = if logx { px(v) } else { l + ((v - x0) / (x1 - x0) * pw as f64) as i64 };
        img.line(x, t + ph, x, t + ph + 5, [0, 0, 0]);
        img.text(x as usize, (t + ph + 10) as usize, &short(v), 1, [0, 0, 0]);
    }
    for v in ticks(y0, y1, logy) {
        let y = if logy { py(v) } else { t + ph - ((v - y0) / (y1 - y0) * ph as f64) as i64 };
        img.line(l - 5, y, l, y, [0, 0, 0]);
        img.line(l, y, l + pw, y, [235, 235, 235]);
        img.text(10, (y as usize).saturating_sub(4), &short(v), 1, [0, 0, 0]);
    }
    img.text((l + pw / 2) as usize - 80, h - 22, xl, 1, [0, 0, 0]);
    img.text(10, (t - 14) as usize, yl, 1, [0, 0, 0]);
    for (i, (name, s)) in series.iter().enumerate() {
        let c = palette(i);
        let okp: Vec<&(f64, f64)> = s.iter().filter(|p| ok(p)).collect();
        for wnd in okp.windows(2) {
            img.thick(px(wnd[0].0), py(wnd[0].1), px(wnd[1].0), py(wnd[1].1), 2, c);
        }
        for p in &okp {
            img.rect(px(p.0) - 2, py(p.1) - 2, px(p.0) + 2, py(p.1) + 2, c);
        }
        let ly = (t + 6 + 18 * i as i64) as usize;
        img.rect(l + pw + 15, ly as i64, l + pw + 35, ly as i64 + 8, c);
        img.text((l + pw + 42) as usize, ly, name, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

/// Data's sizes for the run's head: (people, demand a head of each service).
pub fn describe_year(y: i32) -> String {
    let s: Vec<String> = services_at(y).iter().map(|(k, v)| format!("{k} {v:.3e}")).collect();
    format!("{y}: {:.0} people; a head: {}", people(y), s.join(", "))
}

/// The region: the generic endowment over a land of `land_km2` (stage 1's rule), a stand-in for an
/// island of the game's size.
pub fn region_generic(d: &mut Data, land_km2: f64) {
    let mut w = d.world.clone();
    w.land_km2 = land_km2;
    *d = Data::load(w);
}

/// The region from one played area of stage 2s (`crust_planets --lands`): its land's area, and every
/// ore of a type the crust lays given the tonnes the area holds of it at its band of depth (stage 2s's
/// metal × stage 1's grade shares); ores of such types the area lacks are taken away. Types the crust
/// gives no metal to (limestone, sand, clay, sea water) keep stage 1's unbounded supply. Returns the
/// area's land in km2.
pub fn region_from_land(d: &mut Data, land: &crate::sites_land::Land) -> f64 {
    let ks = crate::crust::ks(d);
    let land_cells = (0..land.cells()).filter(|&c| land.is_land(c)).count();
    let km2 = land_cells as f64 * land.cell_km * land.cell_km;
    let mut w = d.world.clone();
    w.land_km2 = km2;
    let extras_d = Data::load(w);
    *d = extras_d;
    // metal by (type, band)
    let mut metal: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for cell in &land.deposits {
        for e in cell {
            let ty = e.ty as usize;
            if ty >= d.deposits.len() {
                continue;
            }
            let m = e.xvol_t * ks[ty] * d.world.abundance_factor(&d.deposits[ty].element);
            *metal.entry((ty, e.band as usize)).or_insert(0.0) += m;
        }
    }
    let band_of = |depth: f64| crate::deposits::DEPTHS.iter().position(|&(a, b)| depth >= a && depth < b).unwrap_or(0);
    let mut keep = vec![true; d.ores.len()];
    for (i, o) in d.ores.iter_mut().enumerate() {
        if o.tonnes.is_none() {
            continue;
        }
        let band = band_of(o.depth_m);
        let gshare = crate::deposits::GRADES.iter().find(|g| g.0 == o.grade).map(|g| g.2).unwrap_or(0.25);
        let mt = metal.get(&(o.deposit, band)).copied().unwrap_or(0.0);
        if mt <= 0.0 {
            keep[i] = false;
        } else {
            o.tonnes = Some(mt * gshare / o.grade_frac.max(1e-30));
        }
    }
    let mut k = keep.iter();
    d.ores.retain(|_| *k.next().unwrap());
    km2
}

// ---------------------------------------------------------------- the invariants

/// The recursion's books: no allowed row makes any of its outputs for less than that output's price
/// (the choice of technique has found the cheapest), and the chosen row of each priced good makes it
/// for exactly its price. Returns (the largest undercut of a price by any row, the largest gap between a
/// chosen row's unit cost and its good's price), both relative to the price.
pub fn books_recursion(m: &Menu, allowed: &[bool], p: &Prices, rent: &[f64]) -> (f64, f64) {
    let mut under: f64 = 0.0;
    let mut gap: f64 = 0.0;
    for (r, row) in m.rows.iter().enumerate() {
        if !allowed[r] || row.ins.iter().any(|i| !p.p[i.0].is_finite()) {
            continue;
        }
        let c = row.hours() + row.ins.iter().map(|&(g, q)| q * p.p[g]).sum::<f64>() + row.sites.iter().map(|&(s, q)| q * rent[s]).sum::<f64>();
        for &(g, q) in &row.outs {
            let a = row.in_of(g);
            if q <= a || !p.p[g].is_finite() {
                continue;
            }
            let u = (c - a * p.p[g]) / (q - a);
            if u.is_nan() {
                continue; // a NaN cost is no price, never a free good
            }
            let u = u.max(0.0);
            let scale = p.p[g].abs().max(1e-300);
            under = under.max((p.p[g] - u) / scale);
            if p.best[g] == Some(r) {
                gap = gap.max((u - p.p[g]).abs() / scale);
            }
        }
    }
    (under, gap)
}

/// The quantities' balance: for every good, what the rows make, less what they take and the final
/// demand, must not fall short. Returns the largest shortfall relative to the good's throughput.
pub fn shortfall(m: &Menu, x: &[f64], demand: &[f64]) -> f64 {
    let mut made = vec![0.0; m.goods.len()];
    let mut taken = demand.to_vec();
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        for &(g, q) in &row.outs {
            made[g] += x[r] * q;
        }
        for &(g, q) in &row.ins {
            taken[g] += x[r] * q;
        }
    }
    let worst = (0..m.goods.len()).map(|g| (((taken[g] - made[g]) / made[g].max(taken[g]).max(1e-300)).max(0.0), g)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
    if worst.0 > 1e-6 && std::env::var("MATTER_DEBUG").is_ok() {
        eprintln!("  short: {} made {:.3e} taken {:.3e}", m.goods[worst.1].name, made[worst.1], taken[worst.1]);
    }
    worst.0
}

/// What the logit costs: of the rows at work, the largest share by which a row's unit cost passes its
/// good's price (a row at work on a dearer way loses that much), and the hours of the whole solve against
/// what the same quantities would cost at each good's price (the extra hours the mixing spends).
pub fn logit_cost(m: &Menu, s: &Solve) -> (f64, f64) {
    let mut worst: f64 = 0.0;
    let mut spent = 0.0;
    for (r, row) in m.rows.iter().enumerate() {
        if s.x[r] <= 0.0 {
            continue;
        }
        spent += s.x[r] * row.hours();
        if row.ins.iter().any(|i| !s.p.p[i.0].is_finite()) {
            continue;
        }
        let c = row.hours() + row.ins.iter().map(|&(g, q)| q * s.p.p[g]).sum::<f64>() + row.sites.iter().map(|&(t, q)| q * s.rent[t]).sum::<f64>();
        let rev: f64 = row.outs.iter().map(|&(g, q)| q * s.p.p[g]).sum();
        if rev > 0.0 && row.outs.len() == 1 {
            worst = worst.max((c - rev) / rev);
        }
    }
    let at_price: f64 = s.demand.iter().zip(&s.p.p).filter(|(d, p)| **d > 0.0 && p.is_finite()).map(|(d, p)| d * p).sum();
    let rents: f64 = (0..m.sites.len()).map(|t| s.used[t] * s.rent[t]).sum();
    (worst, spent / (at_price - rents).max(1e-300) - 1.0)
}

/// The atoms' books on a menu: the largest imbalance of any row, moles.
pub fn atoms(m: &Menu, n_el: usize) -> f64 {
    m.rows.iter().map(|r| m.imbalance(r, n_el).iter().fold(0.0f64, |a, x| a.max(x.abs()))).fold(0.0, f64::max)
}

/// The linear programme as the check on a year's solve: the same menu, know-how, demand and capacities,
/// least hours, stage 2s's sparse simplex. Returns the solution, the solver's report, the rows kept, and
/// the programme's books (the largest profit of any row, the largest of an active row).
pub fn check_lp(m: &Menu, top: &Top, y: i32) -> (crate::lp::Solution, crate::sites_lp::Report, usize, (f64, f64)) {
    let mut mc = m.clone();
    for (s, c) in caps(m, y).into_iter().enumerate() {
        mc.sites[s].cap = c;
    }
    let cap = capability(y, top);
    let allowed = mc.allowed(&cap);
    let dem = demand(&mc, top, y);
    let (prob, goods, rows, capped) = crate::sites_lp::menu_problem(&mc, &allowed, &dem);
    let (sol, rep) = crate::sites_lp::solve(&prob);
    let mut prices = vec![0.0; mc.goods.len()];
    let mut rents = vec![0.0; mc.sites.len()];
    let mut books = (f64::NAN, f64::NAN);
    if sol.status == crate::lp::Status::Optimal {
        for (k, &g) in goods.iter().enumerate() {
            prices[g] = sol.prices[k];
        }
        for (k, &s) in capped.iter().enumerate() {
            rents[s] = sol.rents[k];
        }
        // goods the programme left out cannot be made from what it kept: no price
        let kept: std::collections::HashSet<usize> = goods.iter().copied().collect();
        for g in 0..mc.goods.len() {
            if !kept.contains(&g) {
                prices[g] = f64::INFINITY;
            }
        }
        let mut allowed_kept = vec![false; mc.rows.len()];
        for &r in &rows {
            allowed_kept[r] = true;
        }
        books = solve::books(&mc, &allowed_kept, &prices, &rents, &sol.x, &rows);
    }
    let n = rows.len();
    (sol, rep, n, books)
}
