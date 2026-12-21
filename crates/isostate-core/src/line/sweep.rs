//! The month played as one sweep (a trial beside the passes, chosen by
//! `ISOSTATE_LINE_SWEEP`; off unless set).
//!
//! The passes look for prices at which every good's line, every maker's ask
//! for its inputs, the households' choice and each town's hours at home agree
//! at once. The sweep does not look for that month. It plays the month in the
//! order things happen, once:
//!
//! 1. every way's cost is reckoned from the prices the last month left and
//!    this month's wage, and nothing found this month changes a cost this month;
//! 2. the households choose once, at those prices;
//! 3. each good is found once, the goods the households buy first and then
//!    what their makers take, back to the raw: when a good's line is found its
//!    makers' runs are known, so their asks for their inputs are summed before
//!    an input's own line is found. Where the goods' order turns back on itself
//!    (a ring: coke burnt to make charcoal burnt to make coke), the maker found
//!    later asks what its hands of last month worked up;
//! 4. a month at home's price moves once, half the step toward where the hours
//!    asked of a town meet the hours it has; the month cuts the making alike
//!    where they do not meet (`take_hands`).
//!
//! Prices so follow costs down a chain a stage a month, and what the month
//! leaves the next month's costs read.

use super::*;

thread_local! {
    static SWEEP: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var("ISOSTATE_LINE_SWEEP").is_ok_and(|v| !v.is_empty() && v != "0"));
}

/// Whether this thread's months are played as one sweep.
pub fn on() -> bool {
    SWEEP.get()
}

/// Every month's line on this thread from now is played as one sweep, or found
/// by the passes; `ISOSTATE_LINE_SWEEP` sets it for a whole run.
pub fn set(on: bool) {
    SWEEP.set(on);
}

/// The share of the step toward where the hours asked of a town meet the hours
/// it has that a month at home's price takes each month: picked by hand (0.5
/// swung the price by a third to a half a month, 21 December 2026), so that a
/// price whose hours asked leap at a way's cost closes on its place over
/// months and does not swing about it.
pub const HOME_STEP: f64 = 0.15;

/// The share of the way from what a works reckons it pays for a made good to
/// the month's price that the reckoning moves each month: a works costs its
/// run from what it paid over the last months, not from the last month's price
/// alone. Picked by hand: at the whole way (the last month's price) a maker
/// whose input's price jumps between the shelf and the hand when it stops and
/// starts asking for it stops and starts every other month (tin on planet 2's
/// half start, 1800: 0.5 and 12 by turns), 21 December 2026.
pub const BASIS: f64 = 1.0 / 3.0;

/// `BASIS`, or for a trial `ISOSTATE_SWEEP_BASIS` in its place (1: the
/// last month's price).
pub fn basis_share() -> f64 {
    static X: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *X.get_or_init(|| std::env::var("ISOSTATE_SWEEP_BASIS").ok().and_then(|v| v.trim().parse().ok()).filter(|&x: &f64| x > 0.0 && x <= 1.0).unwrap_or(BASIS))
}

/// FOR THE TRIAL: `ISOSTATE_SWEEP_STEP` in the place of `HOME_STEP`, and
/// `ISOSTATE_SWEEP_POOL=1` for the hours at home handed out as the sweep goes
/// (tried and worse: 10 to 12 hungry months a year on planet 2's half start
/// from 1800, the hours going to the goods found first).
fn trial() -> (f64, bool) {
    static X: std::sync::OnceLock<(f64, bool)> = std::sync::OnceLock::new();
    *X.get_or_init(|| {
        let step = std::env::var("ISOSTATE_SWEEP_STEP").ok().and_then(|v| v.trim().parse().ok()).filter(|&x: &f64| x > 0.0 && x <= 1.0).unwrap_or(HOME_STEP);
        let pool = std::env::var("ISOSTATE_SWEEP_POOL").is_ok_and(|v| !v.is_empty() && v != "0");
        (step, pool)
    })
}

/// What `find` has laid out before its search, for the sweep to read.
pub(super) struct Laid<'a> {
    pub T: usize,
    pub G: usize,
    pub order: &'a [usize],
    pub runs: &'a [Run],
    pub run_ix: &'a [usize],
    pub by_good: &'a [Vec<usize>],
    pub asks: &'a [Ask],
    pub hand_ok: &'a [bool],
    pub home: &'a [f64],
    pub home_floor: &'a [f64],
    pub om_top: &'a [f64],
    pub active: &'a [usize],
    pub serving: &'a [Vec<usize>],
    pub traded: &'a [bool],
    pub freight: &'a [f64],
    pub fuels: &'a [usize],
    pub heat_of: &'a [f64],
    pub spread: f64,
    pub shelf: f64,
}

/// What the sweep leaves for `find` to read off as the passes' last would.
pub(super) struct Swept {
    pub kept: Vec<Option<(Solved, Vec<Way>)>>,
    pub chosen: Vec<Option<Chosen>>,
    pub made_in: Vec<f64>,
    pub home_asked: Vec<f64>,
    pub omega: Vec<f64>,
}

/// The goods a unit of a way's making takes: its goods, and its heat in the mix
/// its fuels' prices at its cell make (or the market's, for the hand), each a
/// unit of the way's runs.
fn takes_of(st: &State, P: &Params, L: &Laid, p: &[f64], priced: &dyn Fn(usize, usize) -> bool, t: usize, inputs: &[(usize, f64)], heat: f64, cell: Option<usize>, out: &mut Vec<(usize, f64)>) {
    out.clear();
    out.extend_from_slice(inputs);
    if heat > 0.0 && !L.fuels.is_empty() {
        let G = L.G;
        let fp: Vec<f64> = L
            .fuels
            .iter()
            .map(|&k| {
                if !priced(t, k) {
                    f64::INFINITY
                } else {
                    match cell {
                        Some(c) => (p[t * G + k] + st.delta[(k, c)]).max(0.25 * p[t * G + k]),
                        None => p[t * G + k],
                    }
                }
            })
            .collect();
        if fp.iter().any(|x| x.is_finite()) {
            let mut mix = vec![0.0; L.fuels.len()];
            crate::econ::heat_mix(&fp, L.heat_of, P.heat_theta, &mut mix);
            for (i, &k) in L.fuels.iter().enumerate() {
                if mix[i] > 0.0 {
                    out.push((k, heat * mix[i] / L.heat_of[i]));
                }
            }
        }
    }
}

/// The month as one sweep, at the prices `p` the last month left (T * G).
pub(super) fn sweep(st: &State, C: &Content, P: &Params, hh: &Households, L: &Laid, p: &[f64], offered: &[f64], omega_was: &[f64], priced: &dyn Fn(usize, usize) -> bool) -> Swept {
    let (T, G) = (L.T, L.G);
    // where each good stands in the order its costs pass (inputs first): the sweep
    // goes the other way, and a maker's input found before the maker is a ring's
    let mut pos = vec![usize::MAX; G];
    for (j, &g) in L.order.iter().enumerate() {
        pos[g] = j;
    }
    // 2. the households choose once
    let chosen: Vec<Option<Chosen>> = (0..T).map(|t| (L.active.contains(&t) && t < hh.towns.len()).then(|| hh.choose(t, &offered[t * G..(t + 1) * G]))).collect();
    // the rings: what each works whose good is found after one of its inputs asks of
    // that input, at the hands it had last month
    let mut back = vec![0.0; T * G];
    let mut buf: Vec<(usize, f64)> = Vec::new();
    for run in L.runs {
        let g = run.good;
        if pos[g] == usize::MAX || !(run.hours > 0.0 && run.fill > 0.0 && run.had > 0.0) {
            continue;
        }
        let x = run.had / (run.hours * run.fill);
        takes_of(st, P, L, p, priced, run.town, &run.inputs, run.heat, Some(run.cell), &mut buf);
        for &(k, v) in &buf {
            if k < G && pos[k] != usize::MAX && pos[k] >= pos[g] {
                back[run.town * G + k] += x * v;
            }
        }
    }
    // what this month's makers found so far ask of each good, and what all of them ask
    let mut ahead = vec![0.0; T * G];
    let mut made_in = vec![0.0; T * G];
    let mut home_asked = vec![0.0; T];
    let mut kept: Vec<Option<(Solved, Vec<Way>)>> = (0..L.order.len()).map(|_| None).collect();
    let (step, pool) = trial();
    // (the pool: the hours each town has left as the sweep hands them out, and the
    // least an hour would have fetched where a good wanted more of them than were left)
    let mut hours_left: Vec<f64> = L.home.to_vec();
    let mut short_worth = vec![f64::INFINITY; T];
    // 3. each good once, the households' first and back to the raw
    for (j, &g) in L.order.iter().enumerate().rev() {
        let mut ways: Vec<Way> = Vec::new();
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); T];
        for &r in &L.by_good[g] {
            let run = &L.runs[r];
            let t = run.town;
            if !(run.cap > 0.0) || !priced(t, g) {
                continue;
            }
            let Some(unit) = unit_cost(st, C, P, run, p, priced, L.spread) else { continue };
            lists[t].push(ways.len());
            ways.push(Way { from: From::Works(run.f), town: t, cost: unit, cap: run.cap });
        }
        let mut hand_unit = vec![f64::NAN; T];
        if L.hand_ok[g] {
            let h = hand_of(C, g).unwrap();
            for &t in L.active {
                if !priced(t, g) || !(L.home[t] > 0.0 && omega_was[t] > 0.0) {
                    continue;
                }
                let mut cost = h.labor * omega_was[t];
                let mut ok = true;
                // (as the passes: a good it takes that came short last month caps its making)
                let mut cap = f64::INFINITY;
                for &(k, q) in &h.inputs {
                    if !priced(t, k) {
                        ok = false;
                        break;
                    }
                    cost += q * p[t * G + k];
                    if st.fill.rows > t && st.fill.cols > k && st.requests.rows > t && st.requests.cols > k && q > 0.0 {
                        let got = st.fill[(t, k)].clamp(0.0, 1.0);
                        if got < 1.0 {
                            cap = cap.min(got * st.requests[(t, k)].max(0.0) / q);
                        }
                    }
                }
                if !(cap > 0.0) {
                    ok = false;
                }
                if h.heat > 0.0 {
                    cost += h.heat * heat_unit(st, C, P, t, None, p, priced);
                }
                let unit = cost / (1.0 - L.spread);
                if pool {
                    cap = cap.min(hours_left[t].max(0.0) / h.labor.max(1e-300));
                }
                if ok && unit.is_finite() && unit > 0.0 && cap > 0.0 {
                    lists[t].push(ways.len());
                    ways.push(Way { from: From::Hand, town: t, cost: unit, cap });
                }
                if pool && ok && unit.is_finite() && unit > 0.0 {
                    hand_unit[t] = unit;
                }
            }
        }
        for list in lists.iter_mut() {
            list.sort_by(|&a, &b| ways[a].cost.total_cmp(&ways[b].cost).then(a.cmp(&b)));
        }
        let row_of = |t: usize| &offered[t * G..(t + 1) * G];
        let ask_of = |t: usize| {
            let k = t * G + g;
            (priced(t, g) && st.town_active[t]).then(|| Ask { fixed: L.asks[k].fixed + ahead[k] + back[k], ..L.asks[k] })
        };
        let works_at = |_: usize, _: f64| -> f64 { 0.0 };
        let reach = |s: usize, t: usize| {
            let c = st.town_cost[(s, t)];
            c.is_finite().then(|| (P.handling, L.freight[s] * C.weight[g] * c))
        };
        let serving = &L.serving[g];
        let buys = |t: usize| !serving.is_empty() && chosen[t].is_some() && t < hh.towns.len();
        let mut hh_at = |t: usize, x: f64| match &chosen[t] {
            Some(c) => hh.one(t, c, serving, row_of(t), g, x),
            None => 0.0,
        };
        let next = |t: usize| next_works(st, C, P, t, g, p, L.spread, priced);
        let solved = solve(T, &ways, &lists, L.active, &ask_of, &works_at, L.traded[g], &reach, &mut hh_at, &buys, &next, L.shelf);
        // its makers' runs are known: what they take of their inputs
        let h = hand_of(C, g);
        for (w, way) in ways.iter().enumerate() {
            let q = solved.gives[w];
            if !(q > 0.0) {
                continue;
            }
            let t = way.town;
            let x = match (way.from, h) {
                (From::Works(f), _) => {
                    let Some(r) = L.run_ix.get(f).and_then(|&i| L.runs.get(i)) else { continue };
                    takes_of(st, P, L, p, priced, t, &r.inputs, r.heat, Some(r.cell), &mut buf);
                    q / (r.yld * r.fill.max(0.05))
                }
                (From::Hand, Some(h)) => {
                    home_asked[t] += q * h.labor;
                    takes_of(st, P, L, p, priced, t, &h.inputs, h.heat, None, &mut buf);
                    q
                }
                _ => continue,
            };
            for &(k, v) in &buf {
                if k >= G {
                    continue;
                }
                made_in[t * G + k] += x * v;
                if pos[k] == usize::MAX || pos[k] < pos[g] {
                    ahead[t * G + k] += x * v;
                }
            }
        }
        if pool && L.hand_ok[g] {
            let h = hand_of(C, g).unwrap();
            for &t in L.active {
                let (c, x) = (hand_unit[t], solved.price[t]);
                // a good whose hand would have made more at its price than the hours left allowed
                let full = ways.iter().enumerate().any(|(w, o)| o.from == From::Hand && o.town == t && solved.gives[w] >= o.cap * (1.0 - 1e-9));
                let none = !ways.iter().any(|o| o.from == From::Hand && o.town == t);
                if c.is_finite() && x.is_finite() && x > c && (full || (none && !(hours_left[t] > 0.0))) && h.labor > 0.0 {
                    short_worth[t] = short_worth[t].min(omega_was[t] + (x - c) * (1.0 - L.spread) / h.labor);
                }
                for (w, o) in ways.iter().enumerate() {
                    if o.from == From::Hand && o.town == t {
                        hours_left[t] -= solved.gives[w] * h.labor;
                    }
                }
            }
        }
        kept[j] = Some((solved, ways));
    }
    // 4. a month at home's price moves once
    let mut omega: Vec<f64> = omega_was.to_vec();
    for &t in L.active {
        if !(L.home[t] > 0.0) || !(omega[t] > 0.0) {
            continue;
        }
        let (x, floor, top) = (m::ln(omega[t]), m::ln(L.home_floor[t]), L.om_top[t]);
        let r = home_asked[t] / L.home[t];
        if pool && short_worth[t].is_finite() && short_worth[t] > omega[t] {
            // the hours ran out: toward the least the last hour would have fetched
            omega[t] = m::exp((x + step * (m::ln(short_worth[t]) - x)).clamp(floor, top));
            continue;
        }
        let over = r > 1.0 + HOME_HELD;
        let under = r < 1.0 - HOME_HELD && x > floor + 1e-12;
        if !(over || under) {
            continue;
        }
        let ly = if r > 0.0 { m::ln(r) } else { floor - x };
        omega[t] = m::exp((x + step * ly).clamp(floor, top));
    }
    Swept { kept, chosen, made_in, home_asked, omega }
}
