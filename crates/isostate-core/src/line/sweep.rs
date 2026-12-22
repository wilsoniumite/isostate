//! The month played as one sweep (docs/rules/prices.md, "The month's line").
//!
//! Nothing is found twice in a month. The month is played in the order things
//! happen, once:
//!
//! 1. every way's cost is reckoned when the month opens: its made goods at what
//!    its maker reckons it pays (`BASIS`: a third of the way from what it
//!    reckoned to each month's price, kept in `State::price_anchor`), the land's
//!    goods at their price, its hours at this month's wage; nothing found this
//!    month changes a cost this month;
//! 2. the households choose once, at the prices the last month left;
//! 3. each good is found once, the goods the households buy first and then
//!    what their makers take, back to the raw: when a good's line is found its
//!    makers' runs are known, so their asks for their inputs are summed before
//!    an input's own line is found. Where the goods' order turns back on itself
//!    (a ring: coke burnt to make charcoal burnt to make coke), the maker found
//!    later asks what its hands of last month worked up;
//! 4. a month at home's price moves once, `HOME_STEP` of the step toward where
//!    the hours asked of a town meet the hours it has; the month cuts the making
//!    alike where they do not meet (`take_hands`).
//!
//! Prices so follow costs down a chain a stage a month, and what the month
//! leaves the next month's costs read. Until 21 December 2026 the month's line
//! was searched for: found again, pass after pass, until every good's line,
//! every maker's ask, the households' choice and each town's hours at home
//! agreed at once. After thirty passes a third of the town-goods still moved,
//! and the first pass of every month threw two thousand prices by up to
//! twenty-five times (docs/DEVLOG.md, 21 December 2026).

use super::*;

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
/// half start, 1800: 0.5 and 12 by turns), 21 December 2026. (Tried and taken
/// out the same day: the hours at home handed out as the sweep goes, each
/// good's hand capped by the hours left. Planet 2's half start from 1800 had
/// 10 and 12 hungry months a year, the hours going to the goods found first.)
pub const BASIS: f64 = 1.0 / 3.0;

/// What `find` has laid out, for the sweep to read.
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
    /// (G): the goods of the land's on the line, and the land's month up its slope
    pub land: &'a [bool],
    pub slope: Option<&'a land::Slope>,
}

/// What the sweep leaves for `find` to read off: each good's line, what the
/// households chose, what the makers take of each good (T * G), the hours at
/// home asked of each town and a month at home's price there, and the heap's
/// entries taken, for the turn's timer.
pub(super) struct Swept {
    pub kept: Vec<Option<(Solved, Vec<Way>)>>,
    pub chosen: Vec<Option<Chosen>>,
    pub made_in: Vec<f64>,
    pub home_asked: Vec<f64>,
    pub omega: Vec<f64>,
    pub pops: u32,
    /// (T * G): for a good of the land's, the dearest step laid for the town's
    /// own land where a kept load's worth ended its steps (`Slope::steps`, the
    /// reach); infinite where the land itself ended them, NaN where none were
    /// laid
    pub reach: Vec<f64>,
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
            let had: Vec<f64> = L.fuels.iter().map(|&k| super::land_share(st, t, k)).collect();
            crate::econ::heat_mix_had(&fp, L.heat_of, P.heat_theta, &had, &mut mix);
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
    let mut pops = 0u32;
    let mut reach_cut = vec![f64::NAN; T * G];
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
                if ok && unit.is_finite() && unit > 0.0 {
                    lists[t].push(ways.len());
                    ways.push(Way { from: From::Hand, town: t, cost: unit, cap });
                }
            }
        }
        // a good of the land's: the land's own month up its slope, a way for each
        // small rise of the price, the first at the least anybody sells at
        if let (Some(slope), true) = (L.slope, L.land[g]) {
            let serves = &L.serving[g];
            let (mut steps, mut wants, mut rungs): (Vec<(f64, f64)>, Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new(), Vec::new());
            for &t in L.active {
                if !priced(t, g) {
                    continue;
                }
                let k = t * G + g;
                let a = &L.asks[k];
                // the month's asking at the price the last month left, and the months
                // of it the shelf will hold past next month's: a glut's length
                let was = offered[k];
                let homes = match &chosen[t] {
                    Some(c) if !serves.is_empty() && t < hh.towns.len() && was.is_finite() => hh.one_sought(t, c, serves, &offered[t * G..(t + 1) * G], g, was, &|j| 1.0 - super::land_share(st, t, j), &mut wants),
                    _ => 0.0,
                };
                let d0 = a.fixed + ahead[k] + back[k] + homes;
                let over = if d0 > 0.0 {
                    ((a.stock - d0).max(0.0) * a.keep - d0) / d0
                } else if a.stock > 0.0 {
                    f64::INFINITY
                } else {
                    0.0
                };
                let kept = a.keep * L.shelf;
                // the price the shelf's surplus is reckoned from: the one that keeps
                // the land's hands, or last month's where the town has no land for it
                let base = if slope.has(t, g) {
                    // (no step dearer than a load kept from last month is worth)
                    let reach = if was.is_finite() && was > 0.0 && kept > 0.0 { was / kept } else { f64::INFINITY };
                    let laid = slope.steps(t, g, st.pexp[(t, g)], kept, over > 0.0, reach, &mut steps, &mut wants);
                    if let (Some((_, cut)), Some(top)) = (laid, steps.last()) {
                        reach_cut[k] = if cut { top.0 } else { f64::INFINITY };
                    }
                    laid.map(|x| x.0)
                } else {
                    steps.clear();
                    (was.is_finite() && was > 0.0).then_some(was)
                };
                // what the shelf will hold past next month's asking is another town's to
                // fetch, at what a kept load is worth: a glut goes where it is wanted
                // before the land makes more. A ladder by depth: the loads that would
                // wait n months at n months' keeping under, so that each load fetched
                // leaves the next a little dearer, and no town's whole surplus is to be
                // had at one price
                if let (Some(base), true) = (base, over > 0.0 && over.is_finite() && d0 > 0.0) {
                    if slope.has(t, g) {
                        slope.ladder(t, g, over, a.keep, &mut rungs);
                    } else {
                        super::land::ladder(over, a.keep, 1.0, 1.0, &mut rungs);
                    }
                    let mut cost = base;
                    for &months in &rungs {
                        cost *= kept;
                        let cap = months * d0;
                        if cap > crate::prices::UNIT_CRUMB && cost > 0.0 {
                            lists[t].push(ways.len());
                            ways.push(Way { from: From::Shelf, town: t, cost, cap });
                        }
                    }
                }
                for &(cost, cap) in &steps {
                    lists[t].push(ways.len());
                    ways.push(Way { from: From::Land, town: t, cost, cap });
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
        let reach = |s: usize, t: usize| {
            let c = st.town_cost[(s, t)];
            c.is_finite().then(|| (P.handling, L.freight[s] * C.weight[g] * c))
        };
        let serving = &L.serving[g];
        let buys = |t: usize| !serving.is_empty() && chosen[t].is_some() && t < hh.towns.len();
        // (a good the land grows: with what its buyers will seek of it when the
        // other goods they chose for the same need are not on the shelf)
        let mut row_x: Vec<f64> = Vec::new();
        let mut hh_at = |t: usize, x: f64| match &chosen[t] {
            Some(c) if L.land[g] => hh.one_sought(t, c, serving, row_of(t), g, x, &|j| 1.0 - super::land_share(st, t, j), &mut row_x),
            Some(c) => hh.one(t, c, serving, row_of(t), g, x),
            None => 0.0,
        };
        let next = |t: usize| next_works(st, C, P, t, g, p, L.spread, priced);
        // (a good of the land's: where every way is full the buyers who read the price
        // take what the ways give, and the month's buyers what the shelf holds)
        let buyers = Buyers { full: L.land[g], shelf: L.land[g] };
        let was = |t: usize| offered[t * G + g];
        let solved = solve(T, &ways, &lists, L.active, &ask_of, L.traded[g], &reach, &mut hh_at, &buys, &next, L.shelf, buyers, &was);
        #[cfg(feature = "caps-count")]
        for &t in L.active {
            // (what is asked at the price found, against what every way together gives)
            let (p, had) = (solved.price[t], solved.need[t]);
            if let (true, Some(a)) = (p.is_finite() && p > 0.0, ask_of(t)) {
                let full = solved.set_by[t] == 5;
                let asked = if full { a.need(a.fixed + if buys(t) { hh_at(t, p) } else { 0.0 }).max(had) } else { had };
                crate::caps!(LineFull, g, asked * p, if full { asked.max(had * (1.0 + 1e-6)) } else { had }, had);
            }
        }
        #[cfg(feature = "caps-count")]
        for (w, way) in ways.iter().enumerate().filter(|(_, w)| w.from == From::Hand) {
            // (a hand no input held back has no cap)
            let full = way.cap.is_finite() && solved.gives[w] >= way.cap * (1.0 - 1e-9);
            crate::caps!(HandInputs, g, 1.0, if full { 2.0 } else { 1.0 }, 1.0);
        }
        pops += solved.pops;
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
        #[cfg(feature = "caps-count")]
        {
            // where the hours asked would set it, with no floor and no top, against where it stands
            let free = m::exp(x + if r > 0.0 { m::ln(r) } else { -10.0 });
            crate::caps!(HomeFloor, t, L.home[t], free, free.max(L.home_floor[t]));
            crate::caps!(HomeReach, t, L.home[t], free, free.min(m::exp(top)));
            if free > L.home_floor[t] {
                let gap = m::ln(free / omega[t]).abs();
                crate::caps!(HomePace, t, L.home[t], m::exp(gap), m::exp(HOME_STEP * gap));
            }
        }
        let over = r > 1.0 + HOME_HELD;
        let under = r < 1.0 - HOME_HELD && x > floor + 1e-12;
        if !(over || under) {
            continue;
        }
        let ly = if r > 0.0 { m::ln(r) } else { floor - x };
        omega[t] = m::exp((x + HOME_STEP * ly).clamp(floor, top));
    }
    Swept { kept, chosen, made_in, home_asked, omega, pops, reach: reach_cut }
}
