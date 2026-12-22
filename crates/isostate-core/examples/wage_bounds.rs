//! The wage between its bounds, read in played histories
//! (docs/designs/wage-bounds.md). It opens saved games and reads; it plays
//! nothing unless asked (`town --month`), and changes no save.
//!
//! **The ceiling** of a class of task in a town is the wage at which the next
//! task of the class would go to a machine (`tasks::next_task`, the wage
//! card's mark): here read for the works, for each sector of the land and for
//! the carting, each with the hands that stand under it. A class stands
//! *on* its ceiling where a found machine takes the next task at the town's
//! own wage, *under* one where the mark is above the wage, and has *none*
//! where no machine can take its next task. That mark stands at the share
//! machines are *meant* to do. The same is read at the share the machines in
//! place do (`Place::real`): where it is under the wage, a hand is paid more
//! than a machine would do its next task for, and the ceiling does not hold.
//!
//! **The floor** has no one reading in the game, and three are printed: what
//! a working month at home is priced at over what the same month is paid for
//! hire (`Line::home_price` over its floor); the wage in bare livings
//! (`State::subcost`, the cost of a head's floors of need); and, for every
//! good a hand can make, its price over what a hand paid the town's wage
//! would make it for.
//!
//!     wage_bounds read SAVE [SAVE ...] [--towns]   each save's region, a table over the saves
//!     wage_bounds years SAVE [--every N]           the region year by year, from the save's records
//!     wage_bounds arrival SAVE                     each machine's coming: its class before and after
//!     wage_bounds floors SAVE [--every N]          every town and year of its books: the wage against making for oneself
//!     wage_bounds town SAVE --town N [--month]     one town taken apart
//!
//! Saves are written by `speed save` (examples/speed.rs).
#![allow(non_snake_case)]

use isostate_core::accounts::{GOODS_FIELDS, KG, KM, KT, METHOD_FIELDS, TOWN_FIELDS};
use isostate_core::content::Content;
use isostate_core::params::Params;
use isostate_core::save::{self, Game};
use isostate_core::state::State;
use isostate_core::state_file::Packed;
use isostate_core::tasks::{self, CLASSES, HAUL, K};
use isostate_core::{line, observer, prices, wants, who_works};

// ---------------------------------------------------------------- the ceiling

/// What stands over a class's hands in one place of work.
#[derive(Clone, Debug, PartialEq)]
enum Mark {
    /// The content closes the class to machines (presence).
    Closed,
    /// No machine of the content works at the class in this place.
    NoMachine,
    /// One does, and none has been found.
    NotFound,
    /// Machines hold the class to their reach, and none reaches further.
    Reach,
    /// Minding a unit costs more than the next task is worth at any wage.
    Never,
    /// The next task (`task`, of 0 to 1) goes to `name` at `wage`.
    At { name: String, wage: f64, task: f64 },
}

/// A found machine takes the next task at the town's own wage where its mark
/// is within this of the wage: `tasks::next_task`'s own rule.
const ON: f64 = 1e-6;
/// And is called near it within this.
const NEAR: f64 = 0.05;

/// The mark over class `k` in town `t` where machines mean to hold `target` of
/// it and `used` says which uses work there: `tasks::next_task`, for any place
/// of work. Read at the wage and the costs the state holds.
fn next_for(st: &State, C: &Content, P: &Params, t: usize, k: usize, target: f64, used: &dyn Fn(&tasks::Use) -> bool) -> Mark {
    if C.tasks.closed[k] {
        return Mark::Closed;
    }
    let here: Vec<usize> = (0..C.tasks.uses.len()).filter(|&u| C.tasks.uses[u].class == k && used(&C.tasks.uses[u])).collect();
    if here.is_empty() {
        return Mark::NoMachine;
    }
    let found: Vec<usize> = here.into_iter().filter(|&u| st.tasks.found.get(u).is_some_and(|&y| y >= 0)).collect();
    if found.is_empty() {
        return Mark::NotFound;
    }
    let w = st.wage[t];
    let kn = &C.tasks.spread[k];
    let (mut best, mut never, mut further) = (None::<(String, f64, f64)>, false, false);
    for u in found {
        let us = &C.tasks.uses[u];
        let cost = st.tasks.cost.get(t).and_then(|c| c.get(u)).copied().unwrap_or(f64::NAN);
        if !cost.is_finite() || !(w > 0.0) || us.reach <= target + 1e-9 {
            continue;
        }
        further = true;
        let q = tasks::quality_in(st, P, t, u) * P.tasks.dial / us.scale;
        let (a, m_q) = (cost - us.minders * w / q, us.minders / q);
        let z = target.max(us.from);
        let v = tasks::worth(kn, z);
        let wage = if 1.0 - m_q * v > 1e-12 { a * v / (1.0 - m_q * v) } else { f64::INFINITY };
        let wage = if (wage - w).abs() <= ON * w { w } else { wage };
        if !wage.is_finite() {
            never = true;
        } else if best.as_ref().is_none_or(|b| wage < b.1) {
            best = Some((us.name.clone(), wage, z));
        }
    }
    match best {
        Some((name, wage, task)) => Mark::At { name, wage, task },
        None if never => Mark::Never,
        None if further => Mark::NotFound,
        None => Mark::Reach,
    }
}

/// A place of work in a town: the works, one sector of the land, or the
/// carting. Its hands by class, the work its machines in place did by class
/// (in the hands it would have taken), what machines mean to hold, and the
/// mark over each class.
#[derive(Clone, Debug)]
struct Place {
    what: String,
    hands: [f64; K],
    mach: [f64; K],
    target: [f64; K],
    mark: [Mark; K],
    /// What machines would mean to hold were the wage a tenth higher.
    up: [f64; K],
    /// The mark at the share the machines in place do, not the share meant:
    /// the wage at which the next task a hand still does would go.
    real: [Mark; K],
}

/// The share of each class held on a sector or the carting once the whole
/// tasks are laid on it (`tasks::whole_take`): where hauling machines hold `H`
/// of the hauling, a class with a `theta` loses that part of its hands too.
fn held_whole(sh: &[f64; K], th: &[f64; K], held: &[f64; K]) -> [f64; K] {
    let h = held[HAUL];
    let freed = tasks::whole_freed(sh, th);
    std::array::from_fn(|k| if k != HAUL && th[k] > 0.0 && sh[k] > 0.0 && h > 0.0 && freed > 0.0 { 1.0 - (1.0 - th[k] * h) * (1.0 - held[k]) } else { held[k] })
}

/// The part of a class's work its machines did.
fn part(mach: f64, hands: f64) -> f64 {
    if mach + hands > 0.0 { mach / (mach + hands) } else { 0.0 }
}

/// Town `t`'s places of work as the state stands, and the hands of its works
/// whose method names no class of task.
fn places(st: &State, C: &Content, P: &Params, t: usize) -> (Vec<Place>, f64) {
    let NS = C.NS;
    let none = || -> [Mark; K] { std::array::from_fn(|_| Mark::NoMachine) };
    let mut out = Vec::new();
    // the works
    let mut works = Place { what: "works".into(), hands: [0.0; K], mach: [0.0; K], target: st.tasks.target.get(t).copied().unwrap_or([0.0; K]), mark: none(), up: [0.0; K], real: none() };
    let mut unsplit = 0.0;
    for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t) {
        let m = st.method(f);
        let sh = C.tasks.method.get(m).copied().unwrap_or([0.0; K]);
        if sh.iter().sum::<f64>() <= 0.0 {
            unsplit += st.f_labor[f];
            continue;
        }
        let base = st.f_labor[f] / st.tasks.f_factor.get(f).copied().unwrap_or(1.0).max(1e-12);
        let held = st.tasks.f_held.get(f).and_then(|h| tasks::adjust(st, C, P, t, m, h)).map_or([0.0; K], |a| a.held);
        for k in 0..K {
            works.hands[k] += base * sh[k] * (1.0 - held[k]);
            works.mach[k] += base * sh[k] * held[k];
        }
    }
    for k in 0..K {
        works.mark[k] = next_for(st, C, P, t, k, works.target[k], &|u| u.on_works); works.real[k] = next_for(st, C, P, t, k, part(works.mach[k], works.hands[k]), &|u| u.on_works); works.up[k] = target_at(st, C, P, t, k, 1.1, &|u| u.on_works);
    }
    out.push(works);
    // the land, sector by sector
    let mut land = vec![0.0; NS];
    for u in 0..st.ex_labor.len().min(st.ex_town.len()).min(st.ex_sector.len()) {
        if st.ex_town[u] == t && st.ex_sector[u] < NS {
            land[st.ex_sector[u]] += st.ex_labor[u];
        }
    }
    for s in (0..NS).filter(|&s| land[s] > 0.0) {
        let sh = C.tasks.sector.get(s).copied().unwrap_or([0.0; K]);
        if sh.iter().sum::<f64>() <= 0.0 {
            unsplit += land[s];
            continue;
        }
        let th = C.tasks.whole_sector.get(s).copied().unwrap_or([0.0; K]);
        let raw = st.tasks.land_held.get(t).and_then(|r| r.get(s)).copied().unwrap_or([0.0; K]);
        let held = held_whole(&sh, &th, &raw);
        let left: f64 = (0..K).map(|k| sh[k] * (1.0 - held[k])).sum();
        let work = st.tasks.land_work.get(t * NS + s).copied().unwrap_or(0.0);
        let target = st.tasks.land_target.get(t).and_then(|r| r.get(s)).copied().unwrap_or([0.0; K]);
        let mut p = Place { what: C.sector_name[s].clone(), hands: [0.0; K], mach: [0.0; K], target, mark: none(), up: [0.0; K], real: none() };
        for k in 0..K {
            // (the machines' minders are spread over the classes with the hands)
            p.hands[k] = if left > 0.0 { land[s] * sh[k] * (1.0 - held[k]) / left } else { 0.0 };
            p.mach[k] = work * sh[k] * held[k];
            p.mark[k] = next_for(st, C, P, t, k, target[k], &|u| u.on_land(s, P)); p.real[k] = next_for(st, C, P, t, k, part(p.mach[k], p.hands[k]), &|u| u.on_land(s, P)); p.up[k] = target_at(st, C, P, t, k, 1.1, &|u| u.on_land(s, P));
        }
        out.push(p);
    }
    // the carting
    let carters = st.carters.get(t).copied().unwrap_or(0.0);
    if carters > 0.0 {
        let sh = C.tasks.carting;
        let raw = st.tasks.cart_held.get(t).copied().unwrap_or([0.0; K]);
        let held = held_whole(&sh, &C.tasks.whole_carting, &raw);
        let left: f64 = (0..K).map(|k| sh[k] * (1.0 - held[k])).sum();
        let work = st.tasks.cart_work.get(t).copied().unwrap_or(0.0);
        let target = st.tasks.cart_target.get(t).copied().unwrap_or([0.0; K]);
        let mut p = Place { what: "carting".into(), hands: [0.0; K], mach: [0.0; K], target, mark: none(), up: [0.0; K], real: none() };
        for k in 0..K {
            p.hands[k] = if left > 0.0 { carters * sh[k] * (1.0 - held[k]) / left } else { 0.0 };
            p.mach[k] = work * sh[k] * held[k];
            p.mark[k] = next_for(st, C, P, t, k, target[k], &|u| u.on_carts(P)); p.real[k] = next_for(st, C, P, t, k, part(p.mach[k], p.hands[k]), &|u| u.on_carts(P)); p.up[k] = target_at(st, C, P, t, k, 1.1, &|u| u.on_carts(P));
        }
        out.push(p);
    }
    (out, unsplit)
}

/// Where a class's hands stand, a town's or the region's: the hands, the work
/// machines did in their place, and the hands by what stands over them. `over`
/// keeps each mark over the wage with its hands, for the median.
#[derive(Clone, Debug, Default)]
struct Stand {
    hands: f64,
    mach: f64,
    on: f64,
    near: f64,
    under: f64,
    over: Vec<(f64, f64)>,
    /// closed, no machine, not found, at reach, never
    none: [f64; 5],
}

impl Stand {
    fn add(&mut self, hands: f64, mach: f64, mark: &Mark, w: f64) {
        self.hands += hands;
        self.mach += mach;
        match mark {
            Mark::Closed => self.none[0] += hands,
            Mark::NoMachine => self.none[1] += hands,
            Mark::NotFound => self.none[2] += hands,
            Mark::Reach => self.none[3] += hands,
            Mark::Never => self.none[4] += hands,
            Mark::At { wage, .. } => {
                let r = wage / w;
                if (r - 1.0).abs() <= ON {
                    self.on += hands;
                } else if r < 1.0 {
                    self.under += hands;
                } else if r <= 1.0 + NEAR {
                    self.near += hands;
                } else {
                    self.over.push((r, hands));
                }
            }
        }
    }
    fn join(&mut self, o: &Stand) {
        self.hands += o.hands;
        self.mach += o.mach;
        self.on += o.on;
        self.near += o.near;
        self.under += o.under;
        self.over.extend_from_slice(&o.over);
        for i in 0..5 {
            self.none[i] += o.none[i];
        }
    }
    fn over_hands(&self) -> f64 {
        self.over.iter().map(|x| x.1).sum()
    }
    fn none_hands(&self) -> f64 {
        self.none.iter().sum()
    }
    /// The median mark over the wage among the hands under a mark above it.
    fn over_median(&self) -> f64 {
        median(&self.over)
    }
    /// The class's standing in words: the share of its hands on the ceiling,
    /// under one (with the median mark over the wage) and with none.
    fn words(&self) -> String {
        if !(self.hands > 0.0) {
            return "no hands".into();
        }
        let pc = |x: f64| 100.0 * x / self.hands;
        let mut parts = Vec::new();
        if self.on > 0.0 {
            parts.push(format!("on {:.0}%", pc(self.on)));
        }
        if self.near > 0.0 {
            parts.push(format!("near {:.0}%", pc(self.near)));
        }
        if self.under > 0.0 {
            parts.push(format!("mark below {:.0}%", pc(self.under)));
        }
        if !self.over.is_empty() {
            parts.push(format!("under {:.0}% (x{:.2})", pc(self.over_hands()), self.over_median()));
        }
        if self.none_hands() > 0.0 {
            let why = ["closed", "no machine", "not found", "at reach", "never"];
            let most = (0..5).max_by(|&a, &b| self.none[a].total_cmp(&self.none[b])).unwrap();
            parts.push(format!("none {:.0}% ({})", pc(self.none_hands()), why[most]));
        }
        parts.join(", ")
    }
}

/// The weighted median of (value, weight) pairs; NaN with none.
fn median(v: &[(f64, f64)]) -> f64 {
    let mut v: Vec<(f64, f64)> = v.iter().copied().filter(|x| x.1 > 0.0 && x.0.is_finite()).collect();
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let all: f64 = v.iter().map(|x| x.1).sum();
    let mut run = 0.0;
    for &(x, w) in &v {
        run += w;
        if run >= 0.5 * all {
            return x;
        }
    }
    v[v.len() - 1].0
}

// ---------------------------------------------------------------- the floor

/// A town's floor, in its three readings.
#[derive(Clone, Debug, Default)]
struct Floor {
    /// The hours at home: working months a month, and the same in hands.
    months: f64,
    home_hands: f64,
    /// What a month at home is paid at the town's wage, and the line's price of it.
    least: f64,
    price: f64,
    /// The cost of a head's floors of need a month.
    bare: f64,
    /// What the households spent in the last year of the books on goods a hand
    /// can make (at December's prices), split by the price over the hand's
    /// cost at the wage: under 0.95 of it, within 5% of it, over it; and the
    /// same spending at the hand's cost at the wage. And what they spent on
    /// goods no hand can make.
    spent: [f64; 3],
    at_hand: f64,
    no_hand: f64,
    /// The same spending on goods a works standing in the town makes: at the
    /// price, and at what a unit cost those works to run over the year (their
    /// plant's mean; `Was::cost_year`, the hands, inputs, heat and carting,
    /// without the plant's keep).
    works: [f64; 2],
}

/// By good: the least, and the plant's mean, of what a unit cost town `t`'s
/// standing works of it over the year (`Was::cost_year`: a unit at the town's
/// market, its hands at the wage, inputs, heat, carting and the merchants'
/// spread; the plant's wear and return are not in it).
fn works_cost(st: &State, C: &Content, t: usize) -> Vec<Option<(f64, f64)>> {
    let mut sum = vec![(f64::INFINITY, 0.0, 0.0); C.G];
    for f in (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t) {
        let Some(&(g, yld)) = C.method_outputs[st.method(f)].first() else { continue };
        let c = st.line_was.cost_year.get(f).copied().unwrap_or(f64::NAN);
        let cap = st.f_K[f] * yld;
        if c.is_finite() && c > 0.0 && cap > 0.0 {
            sum[g].0 = sum[g].0.min(c);
            sum[g].1 += cap * c;
            sum[g].2 += cap;
        }
    }
    sum.into_iter().map(|(least, a, b)| (b > 0.0).then(|| (least, a / b))).collect()
}

/// A unit of good `g` by hand in town `t` at December's prices, its hours at
/// `month` a working month: the line's own sum (`line/sweep.rs`). None where
/// no hand can make it there or a good it takes has no price.
fn hand_cost(st: &State, C: &Content, P: &Params, t: usize, g: usize, year: i64, month: f64) -> Option<f64> {
    let h = line::hand_of(C, g)?;
    if !line::hand_can(C, st, g, year) || !prices::has_price(st, t, g) {
        return None;
    }
    let mut cost = h.labor * month;
    for &(k, q) in &h.inputs {
        if !prices::has_price(st, t, k) {
            return None;
        }
        cost += q * st.price[(t, k)];
    }
    if h.heat > 0.0 {
        let fuels = &C.fuel_goods;
        let fp: Vec<f64> = fuels.iter().map(|&k| if prices::has_price(st, t, k) { st.price[(t, k)] } else { f64::INFINITY }).collect();
        if fp.iter().all(|x| !x.is_finite()) {
            return None;
        }
        let hf: Vec<f64> = fuels.iter().map(|&k| C.heat[k]).collect();
        let mut share = vec![0.0; fuels.len()];
        cost += h.heat * isostate_core::econ::heat_mix_had(&fp, &hf, P.heat_theta, &line::fuels_had(st, C, t), &mut share);
    }
    let unit = cost / (1.0 - P.merchant_spread.clamp(0.0, 0.99));
    (unit.is_finite() && unit > 0.0).then_some(unit)
}

/// What the hands at home made in the last year of the books in one town, and
/// what a month of it was worth beside a month for hire: at the year's prices,
/// and with every made good at what a unit costs the works that make it (the
/// town's own over the year, or the region's mean where the town has none).
#[derive(Clone, Debug, Default)]
struct Made {
    /// The working months a month the making took, over the hours at home.
    used: f64,
    months: f64,
    /// A month of making over the year's wage a man's month: at the prices.
    price: f64,
    /// The months of it at goods some works in the region makes, over all.
    has_works: f64,
    /// A month at those goods over the wage: at the prices, and at the works' cost.
    of_price: f64,
    of_cost: f64,
    /// The months at them whose making still pays over the wage at the works'
    /// cost, over all the months; and what such a month pays over the wage.
    still: f64,
    still_pays: f64,
    /// The goods that took most of the months: good, share, a month over the
    /// wage at the price, the same at the works' cost (NaN: no works).
    most: Vec<(usize, f64, f64, f64)>,
    /// The months by who bought what they made: each good's by its buyers'
    /// shares in the town (`BUYERS`), what was sent away left out.
    buyers: [f64; BUYERS.len()],
}

/// Who buys, as the books have them, and the name a table gives it.
const BUYERS: [(&str, &str); 7] = [("households", "households"), ("landlords", "owners"), ("works_inputs", "works and hands as materials"), ("works_fuel", "fuel"), ("land", "the land"), ("building", "works' plant and building"), ("projects", "railways and canals")];

/// By good, the region's mean of what a unit cost its works to run over the
/// year, by their plant.
fn region_cost(st: &State, C: &Content) -> Vec<f64> {
    let (mut a, mut b) = (vec![0.0; C.G], vec![0.0; C.G]);
    for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
        let Some(&(g, yld)) = C.method_outputs[st.method(f)].first() else { continue };
        let c = st.line_was.cost_year.get(f).copied().unwrap_or(f64::NAN);
        let cap = st.f_K[f] * yld;
        if c.is_finite() && c > 0.0 && cap > 0.0 {
            a[g] += cap * c;
            b[g] += cap;
        }
    }
    (0..C.G).map(|g| if b[g] > 0.0 { a[g] / b[g] } else { f64::NAN }).collect()
}

fn made_of(st: &State, C: &Content, P: &Params, t: usize, region: &[f64]) -> Option<Made> {
    let k = st.acct.hist.n.checked_sub(1)?;
    let year = st.acct.start_year + k as i64;
    let rec = st.acct.year(k)?;
    let (cm, cp, co) = (col(&GOODS_FIELDS, "made"), col(&GOODS_FIELDS, "price"), col(&METHOD_FIELDS, "out"));
    let w = *rec.towns.get(t * KT + col(&TOWN_FIELDS, "wage"))? as f64;
    if !(w > 0.0) || (t + 1) * C.M * KM > rec.methods.len() {
        return None;
    }
    let mut hand: Vec<f64> = (0..C.G).map(|g| rec.goods[(t * C.G + g) * KG + cm] as f64).collect();
    let made = hand.clone();
    for m in 0..C.M {
        let out = rec.methods[(t * C.M + m) * KM + co] as f64;
        let outs = &C.method_outputs[m];
        if let (true, Some(&(_, first))) = (out > 0.0, outs.first()) {
            for &(g, y) in outs {
                hand[g] -= out * y / first;
            }
        }
    }
    let land: Vec<usize> = C.sector_outputs.iter().flat_map(|o| o.iter().map(|x| x.0)).collect();
    let p: Vec<f64> = (0..C.G).map(|g| rec.goods[(t * C.G + g) * KG + cp] as f64).collect();
    let own = works_cost(st, C, t);
    let cost: Vec<f64> = (0..C.G).map(|g| own[g].map_or(region[g], |x| x.1)).collect();
    let at: Vec<f64> = (0..C.G).map(|g| if p[g] > 0.0 && cost[g].is_finite() { cost[g] } else { p[g] }).collect();
    let mut x = Made { months: who_works::home(st, P, t).0, ..Default::default() };
    let (mut all, mut v, mut lw, mut vp, mut vc, mut ls, mut vs) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for g in 0..C.G {
        // (the books keep single figures: a residue under a thousandth is the rounding's)
        if land.contains(&g) || !(hand[g] > 1e-3 * made[g]) {
            continue;
        }
        let Some((stuff, labor)) = by_hand(st, C, P, &p, g, year) else { continue };
        let l = hand[g] * labor;
        let pays = (p[g] - stuff) / labor / w;
        all += l;
        v += l * pays;
        let mut there = f64::NAN;
        if cost[g].is_finite() {
            if let Some((stuff, labor)) = by_hand(st, C, P, &at, g, year) {
                there = (at[g] - stuff) / labor / w;
                lw += l;
                vp += l * pays;
                vc += l * there;
                if there > 1.0 {
                    ls += l;
                    vs += l * there;
                }
            }
        }
        let took: [f64; BUYERS.len()] = std::array::from_fn(|i| (rec.goods[(t * C.G + g) * KG + col(&GOODS_FIELDS, BUYERS[i].0)] as f64).max(0.0));
        let took_all: f64 = took.iter().sum();
        if took_all > 0.0 {
            for i in 0..took.len() {
                x.buyers[i] += l * took[i] / took_all;
            }
        }
        x.most.push((g, l, pays, there));
    }
    if !(all > 0.0) {
        return None;
    }
    x.most.iter_mut().for_each(|m| m.1 /= all);
    x.buyers.iter_mut().for_each(|b| *b /= all);
    x.most.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    x.used = if x.months > 0.0 { all / 12.0 / x.months } else { f64::NAN };
    x.price = v / all;
    x.has_works = lw / all;
    x.of_price = vp / lw;
    x.of_cost = vc / lw;
    x.still = ls / all;
    x.still_pays = vs / ls;
    Some(x)
}

fn col(fields: &[&str], name: &str) -> usize {
    fields.iter().position(|f| *f == name).unwrap_or_else(|| panic!("the books have no column {name}"))
}

/// What town `t`'s households bought of each good in year `k` of the books
/// (nothing where the books keep no such year).
fn bought(st: &State, C: &Content, k: usize, t: usize) -> Vec<f64> {
    let hh = col(&GOODS_FIELDS, "households");
    match st.acct.year(k) {
        Some(rec) if (t + 1) * C.G * KG <= rec.goods.len() => (0..C.G).map(|g| rec.goods[(t * C.G + g) * KG + hh] as f64).collect(),
        _ => vec![0.0; C.G],
    }
}

fn floor_of(st: &State, C: &Content, P: &Params, t: usize) -> Floor {
    let mut f = Floor::default();
    let (months, hands) = who_works::home(st, P, t);
    let w = st.wage[t];
    f.months = months;
    f.home_hands = hands;
    if months > 0.0 && hands > 0.0 && w > 0.0 {
        f.least = w * hands / months;
        f.price = match st.line_was.home_price.get(t).copied() {
            Some(x) if x.is_finite() && x > 0.0 => x.max(f.least),
            _ => f.least,
        };
    }
    f.bare = st.subcost.get(t).copied().unwrap_or(f64::NAN);
    let year = line::year_of(st, C);
    let q = if st.acct.hist.n > 0 { bought(st, C, st.acct.hist.n - 1, t) } else { vec![0.0; C.G] };
    let works = works_cost(st, C, t);
    for g in 0..C.G {
        let v = q[g] * st.price[(t, g)];
        if !(v > 0.0) || !prices::has_price(st, t, g) {
            continue;
        }
        if let Some((_, mean)) = works[g] {
            f.works[0] += v;
            f.works[1] += q[g] * mean;
        }
        match (f.least > 0.0).then(|| hand_cost(st, C, P, t, g, year, f.least)).flatten() {
            Some(c) => {
                let r = st.price[(t, g)] / c;
                f.spent[if r < 0.95 { 0 } else if r <= 1.05 { 1 } else { 2 }] += v;
                f.at_hand += q[g] * c;
            }
            None => f.no_hand += v,
        }
    }
    f
}

// ---------------------------------------------------------------- what the wage buys

/// The region's first year in the books: its wage (the hands' mean), the cost
/// of a head's floors, and what its households bought and paid.
struct Base {
    year: i64,
    wage: f64,
    bare: f64,
    q: Vec<f64>,
    p: Vec<f64>,
}

/// A town's year in the books: its wage, the cost of a head's floors at the
/// year's prices, its prices and what its households bought.
struct TownYear {
    people: f64,
    hands: f64,
    wage: f64,
    bare: f64,
    p: Vec<f64>,
    q: Vec<f64>,
}

/// The cost of a head's floors of need at the prices `p` (nought: no price).
fn bare_at(C: &Content, needs: &[wants::Need], p: &[f64]) -> f64 {
    let row: Vec<f64> = p.iter().map(|&x| if x > 0.0 { x } else { f64::INFINITY }).collect();
    let shop = wants::Shop::at(&row, &C.servers, needs);
    (0..C.S).map(|s| if shop.least[s].is_finite() { C.subsistence[s] * shop.least[s] } else { 0.0 }).sum()
}

fn town_year(st: &State, C: &Content, needs: &[wants::Need], k: usize, t: usize) -> Option<TownYear> {
    let rec = st.acct.year(k)?;
    let (G, T) = (C.G, rec.towns.len() / KT);
    if t >= T {
        return None;
    }
    let (price, hh) = (col(&GOODS_FIELDS, "price"), col(&GOODS_FIELDS, "households"));
    let row = &rec.towns[t * KT..(t + 1) * KT];
    let p: Vec<f64> = (0..G).map(|g| rec.goods[(t * G + g) * KG + price] as f64).collect();
    let q: Vec<f64> = (0..G).map(|g| rec.goods[(t * G + g) * KG + hh] as f64).collect();
    let people = row[col(&TOWN_FIELDS, "pop")] as f64;
    let wage = row[col(&TOWN_FIELDS, "wage")] as f64;
    if !(people > 0.0 && wage > 0.0) {
        return None;
    }
    Some(TownYear { people, hands: row[col(&TOWN_FIELDS, "supply")] as f64, wage, bare: bare_at(C, needs, &p), p, q })
}

fn base_of(st: &State, C: &Content, needs: &[wants::Need]) -> Option<Base> {
    let rec = st.acct.year(0)?;
    let T = rec.towns.len() / KT;
    let (mut hands, mut pay, mut people, mut bare) = (0.0, 0.0, 0.0, 0.0);
    let (mut q, mut v) = (vec![0.0; C.G], vec![0.0; C.G]);
    for t in 0..T {
        let Some(y) = town_year(st, C, needs, 0, t) else { continue };
        hands += y.hands;
        pay += y.hands * y.wage;
        people += y.people;
        bare += y.people * y.bare;
        for g in 0..C.G {
            if y.q[g] > 0.0 && y.p[g] > 0.0 {
                q[g] += y.q[g];
                v[g] += y.q[g] * y.p[g];
            }
        }
    }
    if !(hands > 0.0 && people > 0.0) {
        return None;
    }
    let p: Vec<f64> = (0..C.G).map(|g| if q[g] > 0.0 { v[g] / q[g] } else { 0.0 }).collect();
    Some(Base { year: st.acct.start_year, wage: pay / hands, bare: bare / people, q, p })
}

/// What a town's wage buys in a year of the books against the region's first
/// year: in bare livings, and over a Fisher index of what households bought
/// (the base's goods at the town's prices, and the town's goods at the base's,
/// each over the goods priced in both). And the share of the base's spending
/// and of the town's that the goods priced in both make.
struct Buys {
    bare: f64,
    fisher: f64,
    matched: [f64; 2],
}

fn buys(C: &Content, b: &Base, y: &TownYear) -> Buys {
    let (mut l1, mut l0, mut p1, mut p0, mut all0, mut all1) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for g in 0..C.G {
        all0 += b.q[g] * b.p[g];
        all1 += y.q[g] * y.p[g];
        if b.p[g] > 0.0 && y.p[g] > 0.0 {
            l1 += b.q[g] * y.p[g];
            l0 += b.q[g] * b.p[g];
            p1 += y.q[g] * y.p[g];
            p0 += y.q[g] * b.p[g];
        }
    }
    let index = if l0 > 0.0 && p0 > 0.0 { ((l1 / l0) * (p1 / p0)).sqrt() } else { f64::NAN };
    Buys { bare: (y.wage / y.bare) / (b.wage / b.bare), fisher: (y.wage / b.wage) / index, matched: [l0 / all0.max(1e-300), p1 / all1.max(1e-300)] }
}

// ---------------------------------------------------------------- a save read

/// One town of a save.
struct TownRead {
    t: usize,
    name: String,
    people: f64,
    hands: f64,
    wage: f64,
    places: Vec<Place>,
    unsplit: f64,
    stand: [Stand; K],
    floor: Floor,
    made: Option<Made>,
    buys: Option<Buys>,
}

/// One save's region.
struct Read {
    file: String,
    goods: Vec<String>,
    year: i64,
    people: f64,
    wage: f64,
    towns: Vec<TownRead>,
    stand: [Stand; K],
    unsplit: f64,
    linked: f64,
    fork: [f64; 3],
    base_year: i64,
    found: Vec<(String, i64)>,
}

fn open(path: &str) -> Game {
    let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    g
}

/// The file's name without its folders: a page quotes no machine's paths.
fn name_of(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

fn read(g: &Game, path: &str) -> Read {
    let (st, C, P) = (&g.sim.st, &g.sim.content, &g.sim.params);
    let year = g.last_year();
    let needs = wants::needs(C, P);
    let base = base_of(st, C, &needs);
    let supply = who_works::supply(st, P);
    let region = region_cost(st, C);
    let mut towns = Vec::new();
    let mut stand: [Stand; K] = Default::default();
    let (mut people, mut hands, mut pay, mut unsplit) = (0.0, 0.0, 0.0, 0.0);
    for t in (0..st.T_max).filter(|&t| st.town_active[t] && st.pop[t] > 0.0) {
        let (pl, un) = places(st, C, P, t);
        let mut s: [Stand; K] = Default::default();
        for p in &pl {
            for k in 0..K {
                if p.hands[k] > 0.0 || p.mach[k] > 0.0 {
                    s[k].add(p.hands[k], p.mach[k], &p.mark[k], st.wage[t]);
                }
            }
        }
        for k in 0..K {
            stand[k].join(&s[k]);
        }
        let by = st.acct.hist.n.checked_sub(1).and_then(|k| town_year(st, C, &needs, k, t));
        people += st.pop[t];
        hands += supply[t];
        pay += supply[t] * st.wage[t];
        unsplit += un;
        towns.push(TownRead {
            t,
            name: st.town_name.get(t).cloned().unwrap_or_default(),
            people: st.pop[t],
            hands: supply[t],
            wage: st.wage[t],
            places: pl,
            unsplit: un,
            stand: s,
            floor: floor_of(st, C, P, t),
            made: made_of(st, C, P, t, &region),
            buys: base.as_ref().zip(by.as_ref()).map(|(b, y)| buys(C, b, y)),
        });
    }
    let series = |name: &str| if st.series.index.contains_key(name) { observer::annual(st.series.get(name), C.start_year, year) / observer::annual(st.series.get(name), C.start_year, C.start_year) } else { f64::NAN };
    let fork = st.gauges.years.iter().rev().find(|y| y.year == year).map_or([f64::NAN; 3], |y| [y.fork_made, y.fork_raw, y.fork_all]);
    let found: Vec<(String, i64)> = C.tasks.uses.iter().enumerate().filter_map(|(u, us)| st.tasks.found.get(u).filter(|&&y| y >= 0).map(|&y| (us.name.clone(), y))).collect();
    Read { file: name_of(path), goods: C.good_name.clone(), year, people, wage: pay / hands.max(1e-300), towns, stand, unsplit, linked: series("real_wage_linked"), fork, base_year: base.map_or(0, |b| b.year), found }
}

fn pc(a: f64, b: f64) -> String {
    if b > 0.0 { format!("{:.0}%", 100.0 * a / b) } else { "-".into() }
}

fn pc1(a: f64, b: f64) -> String {
    if b > 0.0 { format!("{:.1}%", 100.0 * a / b) } else { "-".into() }
}

/// A class's cell of a table: its share of the hands, the share of its work
/// machines do, and where its hands stand.
fn cell(s: &Stand, all: f64) -> String {
    format!("{} of hands; machines {}; {}", pc1(s.hands, all), pc(s.mach, s.hands + s.mach), s.words())
}

/// The people-weighted share, median and greatest of a reading over the towns.
fn spread(v: &[(f64, f64)]) -> (f64, f64) {
    (median(v), v.iter().filter(|x| x.1 > 0.0 && x.0.is_finite()).map(|x| x.0).fold(f64::NAN, f64::max))
}

fn print_read(r: &Read, show_towns: bool) {
    let all: f64 = r.stand.iter().map(|s| s.hands).sum::<f64>() + r.unsplit;
    println!();
    println!("## {}: December {}, {:.0} people in {} towns", r.file, r.year, r.people, r.towns.len());
    println!("machines found: {}", if r.found.is_empty() { "none".to_string() } else { r.found.iter().map(|(n, y)| format!("{n} {y}")).collect::<Vec<_>>().join(", ") });
    println!("the hands' mean wage {:.3}; what it buys against {}: linked {:.2}, in made goods {:.2}, in the land's goods {:.2}, in all {:.2}", r.wage, r.base_year, r.linked, r.fork[0], r.fork[1], r.fork[2]);
    println!("hands read: {:.0} (works, land and carters); {} of them in works and sectors the classes leave out", all, pc1(r.unsplit, all));
    for k in 0..K {
        println!("  {:<8} {}", CLASSES[k], cell(&r.stand[k], all));
    }
    // by place of work: the works, the land, the carting
    let mut by: [[Stand; K]; 3] = Default::default();
    for t in &r.towns {
        for p in &t.places {
            let i = match p.what.as_str() {
                "works" => 0,
                "carting" => 2,
                _ => 1,
            };
            for k in 0..K {
                if p.hands[k] > 0.0 || p.mach[k] > 0.0 {
                    by[i][k].add(p.hands[k], p.mach[k], &p.mark[k], t.wage);
                }
            }
        }
    }
    for (i, what) in ["works", "land", "carting"].iter().enumerate() {
        let h: f64 = by[i].iter().map(|s| s.hands).sum();
        println!("  in the {what} ({} of hands):", pc1(h, all));
        for k in (0..K).filter(|&k| by[i][k].hands > 0.0 || by[i][k].mach > 0.0) {
            println!("    {:<8} {}", CLASSES[k], cell(&by[i][k], all));
        }
    }
    // how hard the ceiling holds: the hands whose tasks would go were the wage a tenth higher
    let mut give = [[0.0; K]; 3];
    let mut waits = [0.0; 3];
    for t in &r.towns {
        for p in &t.places {
            let i = match p.what.as_str() { "works" => 0, "carting" => 2, _ => 1 };
            for k in 0..K {
                let work = p.hands[k] + p.mach[k];
                give[i][k] += work * (p.up[k] - p.target[k]).max(0.0);
                waits[i] += (work * p.target[k] - p.mach[k]).max(0.0);
            }
        }
    }
    let sum: f64 = give.iter().flatten().sum();
    println!(
        "were every wage a tenth higher and every price the same, machines would mean to take {} more of the hands read (works {}, land {}, carting {}); they already mean to take {} more than their plant in place does",
        pc1(sum, all),
        pc1(give[0].iter().sum(), all),
        pc1(give[1].iter().sum(), all),
        pc1(give[2].iter().sum(), all),
        pc1(waits.iter().sum(), all)
    );
    // the floor
    let home: f64 = r.towns.iter().map(|t| t.floor.months).sum();
    let hands: f64 = r.towns.iter().map(|t| t.hands).sum();
    let at_floor: f64 = r.towns.iter().filter(|t| t.floor.price <= t.floor.least * 1.001).map(|t| t.people).sum();
    let over: Vec<(f64, f64)> = r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| (t.floor.price / t.floor.least, t.people)).collect();
    let (med, most) = spread(&over);
    let mean: f64 = r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| t.floor.months * t.floor.price).sum::<f64>() / r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| t.floor.months * t.floor.least).sum::<f64>().max(1e-300);
    println!("the floor: {:.0} working months at home a month beside {:.0} hands for hire; a month at home is priced at its hired pay for {} of the people, over it elsewhere: the median town {:.2} times, the highest {:.2}, the months' mean {:.2}", home, hands, pc(at_floor, r.people), med, most, mean);
    let man: Vec<(f64, f64)> = r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| (t.floor.price / t.wage, t.people)).collect();
    let above: f64 = man.iter().filter(|x| x.0 > 1.0).map(|x| x.1).sum();
    println!("  and over a man's month for hire: the median town {:.2} times, the highest {:.2}; over it for {} of the people", spread(&man).0, spread(&man).1, pc(above, r.people));
    let livings: Vec<(f64, f64)> = r.towns.iter().map(|t| (t.wage / t.floor.bare, t.people)).collect();
    let (lm, _) = spread(&livings);
    let least = livings.iter().map(|x| x.0).fold(f64::NAN, f64::min);
    println!("  a month's wage in bare livings (a head's floors of need): the median town {:.1}, the least {:.1}", lm, least);
    let sp: [f64; 3] = std::array::from_fn(|i| r.towns.iter().map(|t| t.floor.spent[i]).sum());
    let (hand, at, none): (f64, f64, f64) = (sp.iter().sum(), r.towns.iter().map(|t| t.floor.at_hand).sum(), r.towns.iter().map(|t| t.floor.no_hand).sum());
    println!(
        "  of the households' spending on goods, {} is on goods a hand can make; of that, {} is priced under 0.95 of the hand's cost at the wage, {} within 5% of it, {} over it; all of it costs {:.2} times what hands at the wage would make it for",
        pc(hand, hand + none),
        pc(sp[0], hand),
        pc(sp[1], hand),
        pc(sp[2], hand),
        hand / at.max(1e-300)
    );
    let wk: [f64; 2] = std::array::from_fn(|i| r.towns.iter().map(|t| t.floor.works[i]).sum());
    println!(
        "  {} of that spending is on goods a works of the buyer's own town makes: it costs {:.2} times what a unit cost those works to run (hands at the wage, inputs, heat, carting and the merchants' spread; not the plant's keep)",
        pc(wk[0], hand + none),
        wk[0] / wk[1].max(1e-300)
    );
    let b: Vec<(f64, f64)> = r.towns.iter().filter_map(|t| t.buys.as_ref().map(|b| (b.fisher, t.people))).collect();
    let l: Vec<(f64, f64)> = r.towns.iter().filter_map(|t| t.buys.as_ref().map(|b| (b.bare, t.people))).collect();
    println!("  what the towns' wage bought in the year against the region's {}: over what households buy (Fisher), the median town {:.2}; in bare livings {:.2}", r.base_year, median(&b), median(&l));
    let m: [Vec<(f64, f64)>; 2] = std::array::from_fn(|i| r.towns.iter().filter_map(|t| t.buys.as_ref().map(|b| (b.matched[i], t.people))).collect());
    println!("  (goods priced in both make {:.0}% of the base's spending and {:.0}% of the town's, the median town)", 100.0 * median(&m[0]), 100.0 * median(&m[1]));
    if !show_towns {
        return;
    }
    println!();
    println!("| town | people | wage | haul | tend | clerk | judge | presence | a month at home over its hired pay; over a man's wage | bare livings a month | buys against {} (Fisher; bare livings) |", r.base_year);
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let mut order: Vec<&TownRead> = r.towns.iter().collect();
    order.sort_by(|a, b| b.people.total_cmp(&a.people).then(a.t.cmp(&b.t)));
    for t in order {
        let all: f64 = t.stand.iter().map(|s| s.hands).sum::<f64>() + t.unsplit;
        let cells: Vec<String> = (0..K).map(|k| format!("{}; m {}; {}", pc(t.stand[k].hands, all), pc(t.stand[k].mach, t.stand[k].hands + t.stand[k].mach), t.stand[k].words())).collect();
        let buys = t.buys.as_ref().map_or("-".to_string(), |b| format!("{:.2}; {:.2}", b.fisher, b.bare));
        println!(
            "| {} {} | {:.0} | {:.2} | {} | {:.2}; {:.2} | {:.1} | {} |",
            t.t,
            t.name,
            t.people,
            t.wage,
            cells.join(" | "),
            if t.floor.least > 0.0 { t.floor.price / t.floor.least } else { f64::NAN },
            t.floor.price / t.wage,
            t.wage / t.floor.bare,
            buys
        );
    }
}

/// For each class, the hands whose next task a machine would do for less than
/// 1/1.05 of the wage (its mark at the share machines in place do is that far
/// under the wage), over the class's hands; and the median of the wage over
/// that mark among them. And the same over all the hands read.
fn broken(r: &Read) -> ([(f64, f64); K], f64) {
    let mut v: [Vec<(f64, f64)>; K] = Default::default();
    let mut hands = [0.0; K];
    for t in &r.towns {
        for p in &t.places {
            for k in 0..K {
                hands[k] += p.hands[k];
                if let Mark::At { wage, .. } = &p.real[k] {
                    if t.wage > 1.05 * wage {
                        v[k].push((t.wage / wage, p.hands[k]));
                    }
                }
            }
        }
    }
    let sum = |k: usize| v[k].iter().map(|x| x.1).sum::<f64>();
    let all: f64 = hands.iter().sum::<f64>() + r.unsplit;
    (std::array::from_fn(|k| (sum(k) / hands[k].max(1e-300), median(&v[k]))), (0..K).map(sum).sum::<f64>() / all)
}

/// The table over the saves: a row a save.
fn print_table(reads: &[Read]) {
    if reads.len() < 2 {
        return;
    }
    println!();
    println!("### The ceilings, by class (each cell: the class's share of the hands read; the share of its work machines do; where its hands stand)");
    println!();
    println!("| December | people | wage | haul | tend | clerk | judge | presence |");
    println!("|---|---|---|---|---|---|---|---|");
    for r in reads {
        let all: f64 = r.stand.iter().map(|s| s.hands).sum::<f64>() + r.unsplit;
        let cells: Vec<String> = (0..K).map(|k| format!("{}; m {}; {}", pc(r.stand[k].hands, all), pc(r.stand[k].mach, r.stand[k].hands + r.stand[k].mach), r.stand[k].words())).collect();
        println!("| {} | {:.0} | {:.2} | {} |", r.year, r.people, r.wage, cells.join(" | "));
    }
    println!();
    println!("### The ceiling where machines stand (each cell: the share of the class's work machines do, and the share they are meant to; the share of its hands paid over what a machine would do their next task for; the wage over that, the median of those)");
    println!();
    println!("| December | haul | tend | clerk | judge | of all hands read |");
    println!("|---|---|---|---|---|---|");
    for r in reads {
        let (b, all) = broken(r);
        let cells: Vec<String> = (0..K - 1)
            .map(|k| {
                let work = r.stand[k].hands + r.stand[k].mach;
                let meant: f64 = r.towns.iter().flat_map(|t| &t.places).map(|p| (p.hands[k] + p.mach[k]) * p.target[k]).sum();
                format!("{}, {}; {}", pc1(r.stand[k].mach, work), pc1(meant, work), if b[k].0 > 0.0 { format!("{:.0}%; {:.1}", 100.0 * b[k].0, b[k].1) } else { "none".into() })
            })
            .collect();
        println!("| {} | {} | {:.0}% |", r.year, cells.join(" | "), 100.0 * all);
    }
    println!();
    println!("### What the hands at home made, and what a month of it paid over a man's month for hire (the region: the towns' months added up; the medians by people)");
    println!();
    println!("| December | the making's months over the hours at home | a month at the year's prices: the months' mean, median town | of the months, at goods some works makes | a month at those: at the prices, at the works' cost (the months' mean) | the same, median town | months that still pay over the wage at the works' cost, of all; what they pay | towns' people where a month at the works' cost pays over the wage | the goods most made: share of the months, over the wage at the price, at the works' cost |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for r in reads {
        let v: Vec<(&TownRead, &Made)> = r.towns.iter().filter_map(|t| t.made.as_ref().map(|m| (t, m))).collect();
        // (weights: each town's months, in men's months' pay, so a mean is money over money)
        let sum = |f: &dyn Fn(&TownRead, &Made) -> f64| v.iter().map(|(t, m)| f(t, m)).filter(|x| x.is_finite()).sum::<f64>();
        let l = |m: &Made| m.used * m.months;
        let all = sum(&|_, m| l(m));
        let pay = sum(&|t, m| l(m) * t.wage);
        let of = sum(&|_, m| l(m) * m.has_works);
        let ofw = sum(&|t, m| l(m) * m.has_works * t.wage);
        let still = sum(&|_, m| l(m) * m.still);
        let stillw = sum(&|t, m| l(m) * m.still * t.wage);
        let med = |f: &dyn Fn(&Made) -> f64| median(&v.iter().map(|(t, m)| (f(m), t.people)).collect::<Vec<_>>());
        let ppl: f64 = v.iter().map(|x| x.0.people).sum();
        let mut goods: std::collections::BTreeMap<usize, [f64; 4]> = Default::default();
        for (t, m) in &v {
            for &(g, share, a, b) in &m.most {
                let e = goods.entry(g).or_default();
                let x = share * l(m);
                e[0] += x;
                e[1] += x * t.wage;
                e[2] += x * t.wage * a;
                e[3] += x * t.wage * b;
            }
        }
        let mut goods: Vec<(usize, [f64; 4])> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]).then(a.0.cmp(&b.0)));
        println!(
            "| {} | {:.2} | {:.2}, {:.2} | {} | {:.2}, {:.2} | {:.2}, {:.2} | {}; {:.2} | {} | {} |",
            r.year,
            all / sum(&|_, m| m.months),
            sum(&|t, m| l(m) * t.wage * m.price) / pay,
            med(&|m| m.price),
            pc(of, all),
            sum(&|t, m| l(m) * m.has_works * t.wage * m.of_price) / ofw,
            sum(&|t, m| l(m) * m.has_works * t.wage * m.of_cost) / ofw,
            med(&|m| m.of_price),
            med(&|m| m.of_cost),
            pc(still, all),
            sum(&|t, m| l(m) * m.still * t.wage * m.still_pays) / stillw,
            pc(v.iter().filter(|x| x.1.of_cost > 1.0).map(|x| x.0.people).sum(), ppl),
            goods.iter().take(7).map(|(g, e)| format!("{} {} {:.1} {}", r.goods[*g], pc(e[0], all), e[2] / e[1], if e[3].is_finite() { format!("{:.2}", e[3] / e[1]) } else { "no works".into() })).collect::<Vec<_>>().join("; ")
        );
    }
    println!();
    println!("### Who bought what the hands at home made (each good's months by its buyers in the town), and those months over the hands for hire");
    println!();
    println!("| December | {} | the making's months over the hands for hire | households' part of them |", BUYERS.map(|b| b.1).join(" | "));
    println!("|---|{}---|---|", "---|".repeat(BUYERS.len()));
    for r in reads {
        let v: Vec<(&TownRead, &Made)> = r.towns.iter().filter_map(|t| t.made.as_ref().map(|m| (t, m))).collect();
        let l = |m: &Made| m.used * m.months;
        let all: f64 = v.iter().map(|(_, m)| l(m)).sum();
        let by: Vec<f64> = (0..BUYERS.len()).map(|i| v.iter().map(|(_, m)| l(m) * m.buyers[i]).sum()).collect();
        let hands: f64 = v.iter().map(|(t, _)| t.hands).sum();
        println!("| {} | {} | {:.2} | {:.2} |", r.year, by.iter().map(|x| pc(*x, all)).collect::<Vec<_>>().join(" | "), all / hands, by[0] / hands);
    }
    println!();
    println!("### The floor, and what the wage buys");
    println!();
    println!("| December | a month at home over its hired pay: people at 1, median town, highest | over a man's wage: median town, highest, people over 1 | bare livings a month's wage buys, median town | spending on goods a hand can make: under, at, over the hand's cost at the wage | that spending over the hand's cost at the wage | spending on goods the town's own works make, over what they cost those works to run | wage buys against {0}: linked | in made goods | in the land's goods | Fisher, median town | bare livings, median town |", reads[0].base_year);
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    for r in reads {
        let at_floor: f64 = r.towns.iter().filter(|t| t.floor.price <= t.floor.least * 1.001).map(|t| t.people).sum();
        let over: Vec<(f64, f64)> = r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| (t.floor.price / t.floor.least, t.people)).collect();
        let (med, most) = spread(&over);
        let man: Vec<(f64, f64)> = r.towns.iter().filter(|t| t.floor.least > 0.0).map(|t| (t.floor.price / t.wage, t.people)).collect();
        let livings: Vec<(f64, f64)> = r.towns.iter().map(|t| (t.wage / t.floor.bare, t.people)).collect();
        let sp: [f64; 3] = std::array::from_fn(|i| r.towns.iter().map(|t| t.floor.spent[i]).sum());
        let (hand, at): (f64, f64) = (sp.iter().sum(), r.towns.iter().map(|t| t.floor.at_hand).sum());
        let wk: [f64; 2] = std::array::from_fn(|i| r.towns.iter().map(|t| t.floor.works[i]).sum());
        let b: Vec<(f64, f64)> = r.towns.iter().filter_map(|t| t.buys.as_ref().map(|b| (b.fisher, t.people))).collect();
        let l: Vec<(f64, f64)> = r.towns.iter().filter_map(|t| t.buys.as_ref().map(|b| (b.bare, t.people))).collect();
        println!(
            "| {} | {}, {:.2}, {:.1} | {:.2}, {:.1}, {} | {:.1} | {}, {}, {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |",
            r.year,
            pc(at_floor, r.people),
            med,
            most,
            spread(&man).0,
            spread(&man).1,
            pc(man.iter().filter(|x| x.0 > 1.0).map(|x| x.1).sum(), r.people),
            median(&livings),
            pc(sp[0], hand),
            pc(sp[1], hand),
            pc(sp[2], hand),
            hand / at.max(1e-300),
            wk[0] / wk[1].max(1e-300),
            r.linked,
            r.fork[0],
            r.fork[1],
            median(&b),
            median(&l)
        );
    }
}

// ---------------------------------------------------------------- the years, from one save's records

/// The region's wage in year `y` of the books: its hands' mean.
fn region_wage(st: &State, k: usize) -> f64 {
    let Some(rec) = st.acct.year(k) else { return f64::NAN };
    let (cw, cs) = (col(&TOWN_FIELDS, "wage"), col(&TOWN_FIELDS, "supply"));
    let (mut a, mut b) = (0.0, 0.0);
    for t in 0..rec.towns.len() / KT {
        let (w, s) = (rec.towns[t * KT + cw] as f64, rec.towns[t * KT + cs] as f64);
        if w > 0.0 && s > 0.0 {
            a += w * s;
            b += s;
        }
    }
    a / b.max(1e-300)
}

fn years(g: &Game, every: i64) {
    let (st, C) = (&g.sim.st, &g.sim.content);
    let y0 = C.start_year;
    let annual = |name: &str, y: i64| if st.series.index.contains_key(name) { observer::annual(st.series.get(name), y0, y) } else { f64::NAN };
    let linked0 = annual("real_wage_linked", y0);
    println!("| year | people | wage | buys against {y0}: linked | made goods | the land's goods | haul: hands; by machine in works, on land; meant in works; wage over a unit's cost; wage over the machine's cost at the last task held | tend | clerk | judge | presence: hands |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for ty in st.tasks.years.iter().filter(|y| (y.year - y0) % every == 0 || y.year == g.last_year()) {
        let y = ty.year;
        let k = (y - st.acct.start_year).max(0) as usize;
        let cart = C.tasks.carting;
        let hands: [f64; K] = std::array::from_fn(|c| ty.hands[c] + ty.land_hands[c] + ty.carters * cart[c]);
        let all: f64 = hands.iter().sum::<f64>() + ty.minders + ty.land_minders;
        let land = |c: usize, v: &Vec<[f64; K]>| v.iter().map(|r| r[c]).sum::<f64>();
        let fork = st.gauges.years.iter().find(|gy| gy.year == y).map_or([f64::NAN; 2], |gy| [gy.fork_made, gy.fork_raw]);
        let cells: Vec<String> = (0..K - 1)
            .map(|c| {
                format!(
                    "{}; {}, {}; {}; {:.2}; {:.2}",
                    pc1(hands[c], all),
                    pc(ty.held[c], ty.work[c]),
                    pc(land(c, &ty.land_held), land(c, &ty.land_work)),
                    pc(ty.aim[c], ty.work[c]),
                    ty.waterline[c],
                    ty.margin_gap[c]
                )
            })
            .collect();
        println!("| {} | {:.0} | {:.2} | {:.2} | {:.2} | {:.2} | {} | {} |", y, annual("pop", y), region_wage(st, k), annual("real_wage_linked", y) / linked0, fork[0], fork[1], cells.join(" | "), pc1(hands[K - 1], all));
    }
}

/// Each machine's coming, from one save's records: its class in the region
/// some years before and after.
fn arrival(g: &Game) {
    let (st, C) = (&g.sim.st, &g.sim.content);
    let y0 = C.start_year;
    let annual = |name: &str, y: i64| if st.series.index.contains_key(name) { observer::annual(st.series.get(name), y0, y) } else { f64::NAN };
    let linked0 = annual("real_wage_linked", y0);
    let year_of = |y: i64| st.tasks.years.iter().find(|t| t.year == y);
    for (u, us) in C.tasks.uses.iter().enumerate() {
        let found = st.tasks.found.get(u).copied().unwrap_or(-1);
        if found < 0 {
            println!();
            println!("{}: not found by {}", us.name, g.last_year());
            continue;
        }
        let c = us.class;
        let on: Vec<String> = us.on_works.then(|| "works".to_string()).into_iter().chain((0..C.NS).filter(|&s| us.on_sector.get(s) == Some(&true)).map(|s| C.sector_name[s].clone())).chain(us.on_carting.then(|| "carting".to_string())).collect();
        println!();
        println!("### {} ({}; found for {}; on {}; tasks {} to {} of the class)", us.name, CLASSES[c], found, on.join(", "), us.from, us.reach);
        println!();
        println!("| year | wage | linked wage against {y0} | {0}'s hands | their share of all hands | {0} by machine: works | land | carting | meant in works | wage over the cheapest unit's cost (works) | wage over the machine's cost at the last task held | reckoned pay of the class over the mean |", CLASSES[c]);
        println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
        for d in [-20, -10, -5, -1, 0, 1, 2, 5, 10, 20, 30, 50] {
            let y = found + d;
            let Some(ty) = year_of(y) else { continue };
            let k = (y - st.acct.start_year).max(0) as usize;
            let cart = C.tasks.carting;
            let hands: [f64; K] = std::array::from_fn(|i| ty.hands[i] + ty.land_hands[i] + ty.carters * cart[i]);
            let all: f64 = hands.iter().sum::<f64>() + ty.minders + ty.land_minders;
            let land = |v: &Vec<[f64; K]>| v.iter().map(|r| r[c]).sum::<f64>();
            let pay = if c < 4 { annual(&format!("pay_{}", CLASSES[c]), y) } else { f64::NAN };
            println!(
                "| {} | {:.2} | {:.2} | {:.0} | {} | {} | {} | {} | {} | {:.2} | {:.2} | {:.2} |",
                y,
                region_wage(st, k),
                annual("real_wage_linked", y) / linked0,
                hands[c],
                pc1(hands[c], all),
                pc(ty.held[c], ty.work[c]),
                pc(land(&ty.land_held), land(&ty.land_work)),
                if ty.cart_work > 0.0 && c == HAUL { format!("{:.0}%", 100.0 * ty.cart_held) } else { "-".into() },
                pc(ty.aim[c], ty.work[c]),
                ty.waterline[c],
                ty.margin_gap[c],
                pay
            );
        }
    }
}

// ---------------------------------------------------------------- how hard the ceiling holds

/// What machines would hold of class `k` in town `t` were its wage `up` times
/// what it is, every price held: the greatest of the parts the found uses that
/// work there would take (`tasks::end_month`'s own sum, the minders dearer
/// with the wage).
fn target_at(st: &State, C: &Content, P: &Params, t: usize, k: usize, up: f64, used: &dyn Fn(&tasks::Use) -> bool) -> f64 {
    let w = st.wage[t];
    let mut top = 0.0f64;
    for (u, us) in C.tasks.uses.iter().enumerate() {
        let cost = st.tasks.cost.get(t).and_then(|c| c.get(u)).copied().unwrap_or(f64::NAN);
        if us.class != k || C.tasks.closed[k] || !used(us) || !cost.is_finite() || !(w > 0.0) {
            continue;
        }
        let q = tasks::quality_in(st, P, t, u) * P.tasks.dial / us.scale;
        let c = cost + us.minders * w * (up - 1.0) / q;
        top = top.max(tasks::share_at(&C.tasks.spread[k], up * w / c).clamp(us.from, us.reach));
    }
    top
}

// ---------------------------------------------------------------- the floor over every town and year of the books

/// A town's year of the books against what its people could do without the hire.
struct Without {
    year: i64,
    t: usize,
    people: f64,
    /// Hands (for hire, carters and navvies) a head.
    hands: f64,
    wage: f64,
    /// The wage over the cost of one head's floors of need, and the same of a
    /// household: the wage times the hands a head.
    livings: f64,
    family: f64,
    /// What a month spent making, by hand, the hand-made goods the households
    /// bought would have saved them over its materials and fuel at the year's
    /// prices, over the month's wage. NaN where they bought none.
    own: f64,
    /// The share of the households' spending on goods that those goods made,
    /// and the working months a month, over the town's hands, they take by hand.
    share: f64,
    months: f64,
    /// Those of the goods whose making pays more than the hire: the months a
    /// month, over the town's hands, they take; what a month of them saves over
    /// the month's wage; and the gain, over a year's wages, of leaving the hire
    /// for them, the best first and never more months than the hands have.
    best_months: f64,
    best: f64,
    gain: f64,
}

/// Good `g`'s materials and fuel by hand at the year's prices `p` (nought: no
/// price), and its months of work: None where no hand could make it that year.
fn by_hand(st: &State, C: &Content, P: &Params, p: &[f64], g: usize, year: i64) -> Option<(f64, f64)> {
    let h = line::hand_of(C, g)?;
    if !line::hand_can(C, st, g, year) || !(p[g] > 0.0) || !(h.labor > 0.0) {
        return None;
    }
    let mut cost = 0.0;
    for &(k, q) in &h.inputs {
        if !(p[k] > 0.0) {
            return None;
        }
        cost += q * p[k];
    }
    if h.heat > 0.0 {
        let fuels: Vec<usize> = C.fuel_goods.iter().copied().filter(|&k| p[k] > 0.0).collect();
        if fuels.is_empty() {
            return None;
        }
        let fp: Vec<f64> = fuels.iter().map(|&k| p[k]).collect();
        let hf: Vec<f64> = fuels.iter().map(|&k| C.heat[k]).collect();
        let mut share = vec![0.0; fuels.len()];
        cost += h.heat * isostate_core::econ::heat_mix_had(&fp, &hf, P.heat_theta, &vec![1.0; fuels.len()], &mut share);
    }
    Some((cost, h.labor))
}

fn withouts(st: &State, C: &Content, P: &Params) -> Vec<Without> {
    let needs = wants::needs(C, P);
    let (cc, cn) = (col(&TOWN_FIELDS, "carters"), col(&TOWN_FIELDS, "navvies"));
    let mut out = Vec::new();
    for k in 0..st.acct.hist.n {
        let year = st.acct.start_year + k as i64;
        let T = st.acct.year(k).map_or(0, |r| r.towns.len() / KT);
        for t in 0..T {
            let Some(y) = town_year(st, C, &needs, k, t) else { continue };
            let rec = st.acct.year(k).expect("the year read above");
            let hands = y.hands + rec.towns[t * KT + cc] as f64 + rec.towns[t * KT + cn] as f64;
            if !(hands > 0.0 && y.bare > 0.0) {
                continue;
            }
            let (mut all, mut v, mut m, mut l) = (0.0, 0.0, 0.0, 0.0);
            let mut pays: Vec<(f64, f64, usize)> = Vec::new();
            for g in 0..C.G {
                let spent = y.q[g] * y.p[g];
                if !(spent > 0.0) {
                    continue;
                }
                all += spent;
                if let Some((stuff, labor)) = by_hand(st, C, P, &y.p, g, year) {
                    v += spent;
                    m += y.q[g] * stuff;
                    l += y.q[g] * labor;
                    let worth = (y.p[g] - stuff) / labor;
                    if worth > y.wage {
                        pays.push((worth, y.q[g] * labor, g));
                    }
                }
            }
            pays.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
            let (mut left, mut made, mut spent) = (12.0 * hands, 0.0, 0.0);
            for &(worth, months, _) in &pays {
                let x = months.min(left);
                left -= x;
                made += x * worth;
                spent += x;
            }
            out.push(Without {
                best_months: spent / (12.0 * hands),
                best: if spent > 0.0 { made / spent / y.wage } else { f64::NAN },
                gain: (made - spent * y.wage) / (12.0 * hands * y.wage),
                year,
                t,
                people: y.people,
                hands: hands / y.people,
                wage: y.wage,
                livings: y.wage / y.bare,
                family: y.wage * hands / y.people / y.bare,
                own: if l > 0.0 { (v - m) / l / y.wage } else { f64::NAN },
                share: v / all.max(1e-300),
                months: l / 12.0 / hands,
            });
        }
    }
    out
}

fn floors(g: &Game, every: i64, top: usize) {
    let (st, C, P) = (&g.sim.st, &g.sim.content, &g.sim.params);
    let all = withouts(st, C, P);
    let name = |t: usize| st.town_name.get(t).cloned().unwrap_or_default();
    let y0 = st.acct.start_year;
    println!("{} town-years in the books of {} to {}", all.len(), y0, g.last_year());
    println!();
    println!("| years | town-years | a month of making over a month's wage: median (by people), tenth highest | people-years where making paid more than the wage | twice the wage | the wage in one head's bare livings: median, least | a household's: median, least | household under a bare living: town-years | goods a hand can make, of the spending | months they take over the town's hands | of them, goods whose making pays over the wage: months over the hands; a month over the wage; the gain over a year's wages (medians) |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let row = |label: String, v: &[&Without]| {
        let own: Vec<(f64, f64)> = v.iter().map(|x| (x.own, x.people)).filter(|x| x.0.is_finite()).collect();
        let ppl: f64 = own.iter().map(|x| x.1).sum();
        let mut by = own.clone();
        by.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut run = 0.0;
        let ninth = by.iter().find(|x| { run += x.1; run >= 0.1 * ppl }).map_or(f64::NAN, |x| x.0);
        let over = |r: f64| own.iter().filter(|x| x.0 > r).map(|x| x.1).sum::<f64>();
        let liv: Vec<(f64, f64)> = v.iter().map(|x| (x.livings, x.people)).collect();
        let fam: Vec<(f64, f64)> = v.iter().map(|x| (x.family, x.people)).collect();
        let least = |z: &[(f64, f64)]| z.iter().map(|x| x.0).fold(f64::INFINITY, f64::min);
        let sh: Vec<(f64, f64)> = v.iter().map(|x| (x.share, x.people)).collect();
        let mo: Vec<(f64, f64)> = v.iter().map(|x| (x.months, x.people)).collect();
        println!(
            "| {} | {} | {:.2}, {:.2} | {} | {} | {:.1}, {:.2} | {:.1}, {:.2} | {} | {:.0}% | {:.2} | {:.2}; {:.2}; {:.0}% |",
            label,
            v.len(),
            median(&own),
            ninth,
            pc(over(1.0), ppl),
            pc(over(2.0), ppl),
            median(&liv),
            least(&liv),
            median(&fam),
            least(&fam),
            v.iter().filter(|x| x.family < 1.0).count(),
            100.0 * median(&sh),
            median(&mo),
            median(&v.iter().map(|x| (x.best_months, x.people)).collect::<Vec<_>>()),
            median(&v.iter().map(|x| (x.best, x.people)).collect::<Vec<_>>()),
            100.0 * median(&v.iter().map(|x| (x.gain, x.people)).collect::<Vec<_>>())
        );
    };
    let mut from = y0;
    while from <= g.last_year() {
        let v: Vec<&Without> = all.iter().filter(|x| x.year >= from && x.year < from + every).collect();
        if !v.is_empty() {
            row(format!("{}-{}", from, (from + every - 1).min(g.last_year())), &v);
        }
        from += every;
    }
    row("all".into(), &all.iter().collect::<Vec<_>>());
    // do people leave the hire where making pays? the hands a head, by what making pays, each
    // town-year against its own year's region
    println!();
    println!("| making over the wage, fifth of the town-years | from, to | hands a head over the year's median | the wage five years on, against the region's, over now |");
    println!("|---|---|---|---|");
    let mut med = std::collections::BTreeMap::new();
    let mut at = std::collections::BTreeMap::new();
    for y in y0..=g.last_year() {
        let of: Vec<&Without> = all.iter().filter(|x| x.year == y).collect();
        med.insert(y, (median(&of.iter().map(|x| (x.hands, x.people)).collect::<Vec<_>>()), median(&of.iter().map(|x| (x.wage, x.people)).collect::<Vec<_>>())));
        for x in of {
            at.insert((y, x.t), x.wage);
        }
    }
    let mut sorted: Vec<&Without> = all.iter().filter(|x| x.own.is_finite()).collect();
    sorted.sort_by(|a, b| a.own.total_cmp(&b.own).then(a.year.cmp(&b.year)).then(a.t.cmp(&b.t)));
    let n = sorted.len();
    for i in 0..5 {
        let v = &sorted[i * n / 5..(i + 1) * n / 5];
        if v.is_empty() {
            continue;
        }
        let h: Vec<(f64, f64)> = v.iter().map(|x| (x.hands / med[&x.year].0, 1.0)).collect();
        let g5: Vec<(f64, f64)> = v.iter().filter_map(|x| Some((at.get(&(x.year + 5, x.t))? / med[&(x.year + 5)].1 / (x.wage / med[&x.year].1), 1.0))).collect();
        println!("| {} | {:.2}, {:.2} | {:.3} | {:.3} |", i + 1, v[0].own, v[v.len() - 1].own, median(&h), median(&g5));
    }
    // the worst spells: a town's unbroken years where making pays over twice the wage
    println!();
    println!("| town | from | to | people at the end | making over the wage: mean, highest | the wage in one head's bare livings, least |");
    println!("|---|---|---|---|---|---|");
    let T = all.iter().map(|x| x.t + 1).max().unwrap_or(0);
    let mut spells: Vec<(f64, usize, Vec<&Without>)> = Vec::new();
    for t in 0..T {
        let mut cur: Vec<&Without> = Vec::new();
        for x in all.iter().filter(|x| x.t == t) {
            if !cur.is_empty() && (!(x.own > 2.0) || x.year != cur[cur.len() - 1].year + 1) {
                let done = std::mem::take(&mut cur);
                spells.push((done.iter().map(|x| x.people * (x.own - 1.0)).sum(), t, done));
            }
            if x.own > 2.0 {
                cur.push(x);
            }
        }
        if !cur.is_empty() {
            spells.push((cur.iter().map(|x| x.people * (x.own - 1.0)).sum(), t, cur));
        }
    }
    spells.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, t, v) in spells.iter().take(top) {
        println!(
            "| {} {} | {} | {} | {:.0} | {:.1}, {:.1} | {:.1} |",
            t,
            name(*t),
            v[0].year,
            v[v.len() - 1].year,
            v[v.len() - 1].people,
            v.iter().map(|x| x.own).sum::<f64>() / v.len() as f64,
            v.iter().map(|x| x.own).fold(0.0, f64::max),
            v.iter().map(|x| x.livings).fold(f64::INFINITY, f64::min)
        );
    }
    // and the poorest towns by the wage alone
    println!();
    println!("the ten town-years whose household lives nearest a bare living: {}", {
        let mut v: Vec<&Without> = all.iter().collect();
        v.sort_by(|a, b| a.family.total_cmp(&b.family).then(a.year.cmp(&b.year)).then(a.t.cmp(&b.t)));
        v.iter().take(10).map(|x| format!("{} {} {:.2} ({:.0} people)", name(x.t), x.year, x.family, x.people)).collect::<Vec<_>>().join("; ")
    });
}

// ---------------------------------------------------------------- one town taken apart

fn town(g: &mut Game, t: usize, month: bool, top: usize) {
    if month {
        g.month().expect("a month");
    }
    let (st, C, P) = (&g.sim.st, &g.sim.content, &g.sim.params);
    let w = st.wage[t];
    let supply = who_works::supply(st, P);
    println!("town {t} {}: {:.0} people, {:.0} hands for hire, wage {:.4}{}", st.town_name.get(t).cloned().unwrap_or_default(), st.pop[t], supply[t], w, if month { " (a month played from the save)" } else { " (as the save holds it)" });
    let (pl, unsplit) = places(st, C, P, t);
    println!("hands the classes leave out: {unsplit:.0}");
    let mut out: Vec<(f64, String)> = Vec::new();
    for m in (0..C.M).filter(|&m| C.tasks.method.get(m).is_none_or(|s| s.iter().sum::<f64>() <= 0.0)) {
        let h: f64 = (0..st.F_count).filter(|&f| st.f_alive[f] && st.f_town[f] == t && st.method(f) == m).map(|f| st.f_labor[f]).sum();
        out.push((h, C.method_name[m].clone()));
    }
    for s in (0..C.NS).filter(|&s| C.tasks.sector.get(s).is_none_or(|x| x.iter().sum::<f64>() <= 0.0)) {
        let h: f64 = (0..st.ex_labor.len().min(st.ex_town.len()).min(st.ex_sector.len())).filter(|&u| st.ex_town[u] == t && st.ex_sector[u] == s).map(|u| st.ex_labor[u]).sum();
        out.push((h, C.sector_name[s].clone()));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("  most of them: {}", out.iter().take(8).filter(|x| x.0 > 0.0).map(|(h, n)| format!("{n} {h:.0}")).collect::<Vec<_>>().join(", "));
    println!();
    println!("| place | class | hands | machines' work | machines mean to hold | the wage over the mark at the share they hold | the next task | goes to | at the wage | over the town's wage |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for p in &pl {
        for k in 0..K {
            if !(p.hands[k] > 0.0 || p.mach[k] > 0.0) {
                continue;
            }
            let (task, to, at, over) = match &p.mark[k] {
                Mark::At { name, wage, task } => (format!("{task:.3}"), name.clone(), format!("{wage:.3}"), format!("{:.3}", wage / w)),
                other => ("-".into(), format!("{other:?}"), "-".into(), "-".into()),
            };
            let real = if let Mark::At { wage, .. } = &p.real[k] { format!("{:.2}", w / wage) } else { "-".into() };
            println!("| {} | {} | {:.0} | {:.0} | {:.3} | {} | {} | {} | {} | {} |", p.what, CLASSES[k], p.hands[k], p.mach[k], p.target[k], real, task, to, at, over);
        }
    }
    // each found machine's unit in the town
    println!();
    println!("| machine | class | a unit's cost a month | wage over it | a hand is worth, easiest to hardest task | share of the class it would hold |");
    println!("|---|---|---|---|---|---|");
    for (u, us) in C.tasks.uses.iter().enumerate() {
        let cost = st.tasks.cost.get(t).and_then(|c| c.get(u)).copied().unwrap_or(f64::NAN);
        if cost.is_finite() {
            let kn = &C.tasks.spread[us.class];
            println!("| {} | {} | {:.4} | {:.3} | {} to {} | {:.3} |", us.name, CLASSES[us.class], cost, w / cost, kn[0].1, kn[kn.len() - 1].1, st.tasks.share[t][u]);
        }
    }
    // what the machines are made of, and whether it is to be had
    println!();
    println!("| plant good | price | asked in the town last month | of it got | asked in the region | got |");
    println!("|---|---|---|---|---|---|");
    for &gd in &C.tasks.plant_goods {
        let (mut a, mut b) = (0.0, 0.0);
        for i in (0..st.T_max).filter(|&i| st.town_active[i]) {
            a += st.requests[(i, gd)];
            b += st.requests[(i, gd)] * st.fill[(i, gd)].clamp(0.0, 1.0);
        }
        println!("| {} | {:.4} | {:.0} | {} | {:.0} | {} |", C.good_name[gd], st.price[(t, gd)], st.requests[(t, gd)], pc1(st.fill[(t, gd)].clamp(0.0, 1.0), 1.0), a, pc1(b, a));
    }
    // the floor
    let f = floor_of(st, C, P, t);
    println!();
    println!("the hours at home: {:.0} working months a month ({:.0} in hands); a month of them paid at the wage is {:.4}; the line prices it at {:.4}, {:.3} times that and {:.3} of a man's wage", f.months, f.home_hands, f.least, f.price, f.price / f.least, f.price / w);
    if month && st.line.on && st.line.home.len() > t {
        println!("  this month the line asked {:.0} months of the {:.0} there are", st.line.home_asked[t], st.line.home[t]);
    }
    println!("a head's floors of need cost {:.4} a month: the wage is {:.1} of them", f.bare, w / f.bare);
    let year = line::year_of(st, C);
    let q = if st.acct.hist.n > 0 { bought(st, C, st.acct.hist.n - 1, t) } else { vec![0.0; C.G] };
    let mut rows: Vec<(f64, usize)> = (0..C.G).filter(|&gd| q[gd] > 0.0 && prices::has_price(st, t, gd)).map(|gd| (q[gd] * st.price[(t, gd)], gd)).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let all: f64 = rows.iter().map(|r| r.0).sum();
    println!();
    println!("| good | share of the households' spending on goods | price | by hand at the wage | by hand at a month at home's price | price over the hand's cost at the wage | the town's works' unit over the year: least, mean | a month's wage buys | a month of a hand makes | set by |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    let works = works_cost(st, C, t);
    let set = ["no way", "a works", "brought", "the hand", "the buyers between two ways", "a works to be built", "the shelf"];
    for &(v, gd) in rows.iter().take(top) {
        let p = st.price[(t, gd)];
        let (cw, co) = (hand_cost(st, C, P, t, gd, year, f.least), hand_cost(st, C, P, t, gd, year, f.price));
        let by = if month && st.line.on && st.line.set_by.len() > t * C.G + gd { if st.line.made[gd] { set[(st.line.set_by[t * C.G + gd] as usize).min(6)] } else { "the land's rule" } } else { "-" };
        let fm = |x: Option<f64>| x.map_or("-".to_string(), |c| format!("{c:.4}"));
        let made = line::hand_of(C, gd).filter(|_| cw.is_some()).map_or("-".to_string(), |h| format!("{:.2}", 1.0 / h.labor.max(1e-300)));
        let wk = works[gd].map_or("-".to_string(), |(least, mean)| format!("{least:.4}, {mean:.4}"));
        println!("| {} | {} | {:.4} | {} | {} | {} | {} | {:.2} | {} | {} |", C.good_name[gd], pc1(v, all), p, fm(cw), fm(co), cw.map_or("-".to_string(), |c| format!("{:.2}", p / c)), wk, w / p, made, by);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let saves: Vec<&String> = args.iter().skip(1).take_while(|a| !a.starts_with("--")).collect();
    match args.first().map(String::as_str) {
        Some("read") => {
            let mut reads = Vec::new();
            for path in saves {
                let g = open(path);
                let r = read(&g, path);
                print_read(&r, flag("--towns"));
                reads.push(r);
            }
            print_table(&reads);
        }
        Some("years") => {
            let g = open(saves.first().expect("a save"));
            years(&g, arg("--every").map_or(10, |s| s.parse().expect("a count of years")));
        }
        Some("arrival") => arrival(&open(saves.first().expect("a save"))),
        Some("floors") => {
            let g = open(saves.first().expect("a save"));
            floors(&g, arg("--every").map_or(50, |s| s.parse().expect("a count of years")), arg("--top").map_or(15, |s| s.parse().expect("a count")));
        }
        Some("town") => {
            let mut g = open(saves.first().expect("a save"));
            let t = arg("--town").map_or_else(|| (0..g.sim.st.T_max).filter(|&t| g.sim.st.town_active[t]).max_by(|&a, &b| g.sim.st.pop[a].total_cmp(&g.sim.st.pop[b])).expect("a town"), |s| s.parse().expect("a town's number"));
            town(&mut g, t, flag("--month"), arg("--top").map_or(24, |s| s.parse().expect("a count")));
        }
        _ => eprintln!("wage_bounds read SAVE [SAVE ...] [--towns] | years SAVE [--every N] | arrival SAVE | floors SAVE [--every N] [--top N] | town SAVE [--town N] [--month] [--top N]"),
    }
}
