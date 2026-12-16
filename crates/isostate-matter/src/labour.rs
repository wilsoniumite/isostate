//! Machines take tasks as they come, by the game's copied tasks rule at the decade before's prices
//! (docs/designs/matter-labour.md). Asleep behind `p.era.tasks`, which turns `p.era.hand` on too.
//!
//! The tasks pass of the year's menu, after the hand pass and before plant's: in each row of a `schedule`
//! kind, the machines found by the year, priced at the decade before's prices, take the part of each class
//! of its hand hours that the rule gives them (`tasks_rule.rs`, the game's rule copied), cheapest first.
//! The row's labour becomes the hours not held, plus the machines' minders and the interest on them; the
//! machines' run (energy goods) and their wear (`prod:machine:<key>`, a machine taken at 1/(12 x life) a
//! machine-month) join its inputs. Hours and inputs change, nothing else: no good, no row.
//!
//! Matter's numeraire is the hour, so a machine whose cost in hours falls is the real wage rising: that is
//! the whole mechanism. There is no factor for each era.
//!
//! The game's calibrations are inherited as they stand: the schedule's knots, each use's `from`, `reach`,
//! `pace` and `cap` (data/task_rule.toml), and each use's `replaces`, `needs` and `switch` (`GAME_USES`,
//! here). `pace` and `cap` are leaving the game for history's ladders; `quality` below is the one place
//! that reads them, and under `p.era.rungs` it reads each use's ladder instead.
//!
//! Which tasks go through this rule and which are bought as work (lifting, pumping, crushing, grinding,
//! rolling) was decided on 11 December 2026 in planning matter's route, not by the designer, who may
//! overrule it; `through_rule` is the one place that says which rows the rule reads.

use std::cell::Cell;
use std::sync::{Arc, Mutex};

use crate::era::{EraCtx, EraSettings};
use crate::history::Solve;
use crate::kinds::{self, Flag, ProcessKind};
use crate::machines::{self, TaskMachine};
use crate::menu::Menu;
use crate::tasks_rule::{self, Rule, K};

/// The dial on every use's effective quality: one, as in the game.
pub const DIAL: f64 = 1.0;

/// A use's `replaces`, `needs` and `switch`, as the game's `data/tasks.toml` gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameUse {
    pub name: &'static str,
    pub replaces: Option<&'static str>,
    pub needs: &'static [&'static str],
    pub switch: Option<&'static str>,
}

/// COPIED from the game's `data/tasks.toml`, use for use: the game's calibration, not a source.
/// `tests/labour.rs` reads that file at test time and fails if this copy differs. `wide` is not copied:
/// `tasks.tending_wide` is off in the game.
pub const GAME_USES: [GameUse; 15] = [
    GameUse { name: "hoist", replaces: None, needs: &[], switch: None },
    GameUse { name: "electric_drive", replaces: Some("hoist"), needs: &[], switch: None },
    GameUse { name: "tractor", replaces: None, needs: &[], switch: None },
    GameUse { name: "cutter", replaces: Some("hoist"), needs: &[], switch: None },
    GameUse { name: "combine", replaces: None, needs: &[], switch: None },
    GameUse { name: "office_machines", replaces: None, needs: &[], switch: Some("office_machines") },
    GameUse { name: "office_computing", replaces: None, needs: &[], switch: Some("computing") },
    GameUse { name: "models", replaces: None, needs: &[], switch: Some("models") },
    GameUse { name: "moving_line", replaces: None, needs: &["electric_drive"], switch: Some("tending") },
    GameUse { name: "automatic_machine", replaces: None, needs: &[], switch: Some("tending") },
    GameUse { name: "robot", replaces: None, needs: &["office_computing"], switch: Some("tending") },
    GameUse { name: "lights_out_line", replaces: None, needs: &["models"], switch: Some("tending") },
    GameUse { name: "lorry", replaces: None, needs: &[], switch: Some("lorry") },
    GameUse { name: "pit_haulage", replaces: None, needs: &[], switch: None },
    GameUse { name: "pit_minding", replaces: None, needs: &["pit_haulage"], switch: None },
];

/// A use's copied `replaces`, `needs` and `switch`, by its name.
pub fn game_use(name: &str) -> Option<&'static GameUse> {
    GAME_USES.iter().find(|u| u.name == name)
}

/// Whether a switch of the game's rule, by name, is on in matter: the game's rules turn on `computing`,
/// `models`, `office_machines` and `lorry` and leave `tending` off (`TasksParams::game()`); `tending`
/// follows `p.era.tending`, off by default.
pub fn switch_on(s: &EraSettings, name: &str) -> bool {
    match name {
        "tending" => s.tending,
        "computing" | "models" | "office_machines" | "lorry" => true,
        _ => false,
    }
}

/// The land sectors and "carting", the places that are not "works" (the game's words).
pub const SECTORS: [&str; 8] = ["farm", "pasture", "forestry", "quarry", "claypit", "ironmine", "coalmine", "carting"];
/// Every place, "works" first.
pub const PLACES: [&str; 9] = ["works", "farm", "pasture", "forestry", "quarry", "claypit", "ironmine", "coalmine", "carting"];

/// A kind's place: its neighbour if that is a land sector or "carting", otherwise "works" (any kind of the
/// game's works).
pub fn place_of(k: &ProcessKind) -> &'static str {
    SECTORS.iter().find(|s| **s == k.neighbour).copied().unwrap_or("works")
}

/// THE BOUNDARY, in one place: does the rule read this kind's hand hours? A `schedule` kind's are; a keyed
/// kind keeps its hand and machine rows (crops, cloth, sawing, earth, rock, tunnels, carriage, the steel
/// routes, engines, work and draught), and its rows are left as the hand pass leaves them. Tasks physics sets
/// by energy are inputs of work, draught or steam aboard, never in a class's hours, so no machine takes them.
pub fn through_rule(k: &ProcessKind) -> bool {
    k.flag == Flag::Schedule
}

/// THE REACH, in one place: does this machine reach a row at this place? Where it works is matter-machines'
/// (`on`). A later switch could narrow it here (tasks a process has learnt); nothing is built for that.
pub fn reaches(m: &TaskMachine, place: &str) -> bool {
    m.on.iter().any(|o| o == place)
}

/// THE QUALITY, in one place: a machine's quality in `year`. Under `p.era.rungs` (`rungs`), its use's
/// ladder, each rung whole from its idea's year in history (`tasks_rule::ladder_quality`): the world's
/// frontier, whatever year the machine itself was found. Otherwise from the year the machine was found, by its
/// use's copied `pace` and `cap` (the game's old calibration); a use without them is not offered then
/// (`offers`), and is taken here as quality 1.
pub fn quality(rule: &Rule, u: usize, found: i32, year: i32, rungs: bool) -> f64 {
    let us = &rule.uses[u];
    if rungs {
        return tasks_rule::ladder_quality(&us.rungs, year);
    }
    match (us.pace, us.cap) {
        (Some(pace), Some(cap)) => tasks_rule::quality(pace, cap, (year - found).max(0) as f64),
        _ => 1.0,
    }
}

/// Whether use `u` may be offered under these settings: every use with its `pace` and `cap`, and one without
/// them (laid by the game only under its `tasks.rungs`) only under `p.era.rungs`.
pub fn use_offered(s: &EraSettings, rule: &Rule, u: usize) -> bool {
    s.rungs || (rule.uses[u].pace.is_some() && rule.uses[u].cap.is_some())
}

/// The hoist's hands, read as the handling around a lift (docs/designs/matter-labour.md, "The hoist"):
/// lifts an hour, estimated, because no opened source gives a works crane's lifts an hour (a cycle of six
/// minutes)...
pub const HOIST_LIFTS_AN_HOUR: f64 = 10.0;
/// ... at a mean load, tonnes, estimated, because no opened source gives a works crane's mean load (a quarter
/// of its ten tons, the load factor data/machines.toml takes for its run) ...
pub const HOIST_MEAN_LOAD_T: f64 = 2.5;

/// ... times the hand handling of a tonne in a works at matter-haul's own rates (filling, and wheeling one
/// stage of the works' lead): 10 x 2.5 x (0.43 + 0.0244 x 12.8) = 18.56 hands.
pub fn hoist_handling_hands() -> f64 {
    let r = &crate::hauling::handwork().rates;
    HOIST_LIFTS_AN_HOUR * HOIST_MEAN_LOAD_T * (r.fill_h_t + r.lead_m / 1000.0 * r.wheel_h_tkm)
}

/// Settings of this pass that are not switches: sensitivities the example runs beside the default, held
/// for this thread (as plant's `with_source`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opts {
    /// the hoist's hands, in place of `hoist_handling_hands` (222: matter-machines' lifting, a bound)
    pub hoist_hands: Option<f64>,
    /// a worker-month of the era's working month (`rulers::working_month_britain`) in place of 208 hours
    pub working_month: bool,
}

thread_local! {
    static OPTS: Cell<Opts> = const { Cell::new(Opts { hoist_hands: None, working_month: false }) };
}

/// Run `f` with these settings of the pass on this thread, then put the old back.
pub fn with_opts<T>(o: Opts, f: impl FnOnce() -> T) -> T {
    let old = OPTS.with(|c| c.replace(o));
    let out = f();
    OPTS.with(|c| c.set(old));
    out
}

/// The settings in force on this thread.
pub fn opts() -> Opts {
    OPTS.with(|c| c.get())
}

/// One machine's hands, the work of which hands of its class it did when found: `data/machines.toml`'s, but
/// the hoist's (the handling around a lift, or the thread's `hoist_hands`).
pub fn hands_of(m: &TaskMachine) -> f64 {
    if m.key == "hoist" {
        return opts().hoist_hands.unwrap_or_else(hoist_handling_hands);
    }
    m.hands
}

/// The rule's scale for a machine: 1 / (hands x lo(class)), matter-machines' conversion.
pub fn scale_of(rule: &Rule, u: usize, m: &TaskMachine) -> f64 {
    1.0 / (hands_of(m) * rule.spread[rule.uses[u].class][0].1)
}

/// Hours in a worker-month in `year`: 208 (`haul::HOURS_A_MONTH`), or Britain's working month of the era
/// under `Opts::working_month`.
pub fn month_h(year: i32) -> f64 {
    if opts().working_month {
        let h = crate::rulers::working_month_britain(year);
        if h.is_finite() && h > 0.0 {
            return h;
        }
    }
    crate::haul::HOURS_A_MONTH
}

/// A machine offered in a year: what it costs and what it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    /// its index in `machines::table()`, and its use's in the rule
    pub machine: usize,
    pub use_: usize,
    /// its product `prod:machine:<key>`, and its price the decade before, hours (a rented machine: a month)
    pub good: usize,
    pub value_h: f64,
    /// its run a month, (good, amount), and their value the decade before, hours
    pub run: Vec<(usize, f64)>,
    pub run_h: f64,
    /// its wear a machine-month, machines (nought for a rented one), and its interest a machine-month, hours
    pub wear: f64,
    pub interest_h: f64,
    /// its minders, worker-months a month, and its life, years
    pub minders: f64,
    pub life: f64,
    pub quality: f64,
    pub qeff: f64,
    /// a unit's monthly cost, hours (the rule's `unit_cost`)
    pub unit_cost: f64,
    pub rented: bool,
}

/// Every machine of the table, offered or not (None) in the context's year: found by the year, not keyed,
/// its product in the menu with a finite price the decade before, its product's row allowed by the year's
/// capability, and every good of its run priced the decade before. A cost that is not a number is no price,
/// never a free machine.
pub fn offers(cx: &EraCtx, m: &Menu) -> Vec<Option<Offer>> {
    let rule = tasks_rule::rule();
    let table = machines::table();
    let p = &cx.before.p;
    let r = cx.s.r;
    let w = month_h(cx.year);
    let price = |g: usize| p.get(g).copied().unwrap_or(f64::INFINITY);
    table
        .iter()
        .enumerate()
        .map(|(i, mc)| {
            if mc.keyed || mc.found > cx.year {
                return None;
            }
            let u = rule.find(&mc.use_)?;
            if !use_offered(cx.s, &rule, u) {
                return None;
            }
            let good = m.good(&mc.product())?;
            if !m.rows.iter().any(|row| row.main == good && row.class == "machine" && cx.cap.allows(&row.req)) {
                return None;
            }
            let value_h = price(good);
            if !(value_h.is_finite() && value_h >= 0.0) {
                return None;
            }
            let mut run = Vec::new();
            let mut run_h = 0.0;
            for (k, q) in &mc.run {
                let g = m.good(k)?;
                let x = price(g);
                if !(x.is_finite() && x >= 0.0) {
                    return None;
                }
                run.push((g, *q));
                run_h += q * x;
            }
            let (wear, interest_h, plant_h) = if mc.rented {
                (0.0, 0.0, 0.0)
            } else {
                // plant's convention, through its one reader: wear as the product, interest at r on its value
                let ch = crate::plant::charge(value_h, mc.life, r, 1.0);
                if !ch.interest_h.is_finite() {
                    return None;
                }
                (1.0 / (12.0 * mc.life), ch.interest_h / 12.0, value_h)
            };
            let q = quality(&rule, u, mc.found, cx.year, cx.s.rungs);
            let qeff = tasks_rule::qeff(q, DIAL, scale_of(&rule, u, mc));
            let unit_cost = tasks_rule::unit_cost(r.max(0.0), mc.life, plant_h, run_h, mc.minders, w, qeff);
            if !(unit_cost.is_finite() && unit_cost > 0.0) {
                return None;
            }
            Some(Offer { machine: i, use_: u, good, value_h, run, run_h, wear, interest_h, minders: mc.minders, life: mc.life, quality: q, qeff, unit_cost,
                rented: mc.rented })
        })
        .collect()
}

/// The machine that stands for each use of the rule at a place (by the rule's index; None where the use is
/// not offered there): the cheapest offered machine of the use that reaches the place, its switch on, every
/// use it needs offered somewhere this year, and not replaced there by a use offered at the place.
pub fn uses_at(s: &EraSettings, rule: &Rule, table: &[TaskMachine], offers: &[Option<Offer>], place: &str) -> Vec<Option<usize>> {
    let n = rule.uses.len();
    // each use's cheapest offer anywhere (for `needs`) and at this place
    let mut any = vec![false; n];
    let mut here: Vec<Option<usize>> = vec![None; n];
    for o in offers.iter().flatten() {
        let gu = game_use(&rule.uses[o.use_].name);
        if gu.and_then(|g| g.switch).is_some_and(|sw| !switch_on(s, sw)) {
            continue;
        }
        any[o.use_] = true;
        if !reaches(&table[o.machine], place) {
            continue;
        }
        let better = match here[o.use_] {
            None => true,
            Some(j) => o.unit_cost.total_cmp(&offers[j].as_ref().unwrap().unit_cost).is_lt(),
        };
        if better {
            here[o.use_] = Some(o.machine);
        }
    }
    let needs_met = |u: usize| game_use(&rule.uses[u].name).is_none_or(|g| g.needs.iter().all(|nm| rule.find(nm).is_some_and(|v| any[v])));
    let mut out: Vec<Option<usize>> = (0..n).map(|u| here[u].filter(|_| needs_met(u))).collect();
    // a use replaced where its replacement is offered (and its needs met) at this place
    for u in 0..n {
        if out[u].is_none() {
            continue;
        }
        if let Some(gu) = game_use(&rule.uses[u].name) {
            if let Some(v) = gu.replaces.and_then(|nm| rule.find(nm)) {
                out[v] = None;
            }
        }
    }
    out
}

/// The rule at one place in a year: each use's machine (by the rule's index), each use's effective quality,
/// and the parts of each class the uses hold, cheapest first (`tasks_rule::all_parts`, at a worker-month of
/// `w` hours).
#[derive(Clone, Debug, PartialEq)]
pub struct AtPlace {
    pub machine: Vec<Option<usize>>,
    pub qeff: Vec<f64>,
    pub parts: [Vec<tasks_rule::Part>; K],
}

/// The rule at one place, from the year's offers.
pub fn at_place(s: &EraSettings, rule: &Rule, table: &[TaskMachine], offers: &[Option<Offer>], w: f64, place: &str) -> AtPlace {
    let um = uses_at(s, rule, table, offers, place);
    let cost: Vec<f64> = um.iter().map(|x| x.map(|i| offers[i].as_ref().unwrap().unit_cost).unwrap_or(f64::INFINITY)).collect();
    let qeff: Vec<f64> = um.iter().map(|x| x.map(|i| offers[i].as_ref().unwrap().qeff).unwrap_or(1.0)).collect();
    let parts = tasks_rule::all_parts(rule, w, &cost, &|u| um[u].is_some());
    AtPlace { machine: um, qeff, parts }
}

/// What the machines take of one row, for one unit of its activity.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    /// the row's hand hours by class (the hand split), and the share of each class held
    pub hand: [f64; K],
    pub held: [f64; K],
    /// machine-months of each machine (by its index in the table)
    pub machines: Vec<(usize, f64)>,
    /// hours: minders, and the interest on the machines
    pub minders_h: f64,
    pub interest_h: f64,
}

impl Take {
    /// The row's labour after the machines: the hours not held, the minders and the interest.
    pub fn labour(&self) -> f64 {
        (0..K).map(|k| self.hand[k] * (1.0 - self.held[k])).sum::<f64>() + self.minders_h + self.interest_h
    }
}

/// A row's hand hours by class: its split read on the year's menu after the hand pass, held to the hours the
/// hand pass gave it (`labour`, the hand split's sum). The two differ only where a split reads the row's own
/// hours, which the hand pass has just set: a drawn work with no price the decade before, whose fee is read
/// from its own cost. Where they agree to 1e-12 the split stands as it is.
pub fn hand_hours(split: [f64; K], labour: f64) -> [f64; K] {
    let tot: f64 = split.iter().sum();
    if tot > 0.0 && labour.is_finite() && labour >= 0.0 && (labour - tot).abs() > 1e-12 * tot {
        let f = labour / tot;
        return split.map(|x| x * f);
    }
    split
}

/// `takes` from the menu itself: the hand pass applied to a copy first, as `era::menu_at` applies it.
pub fn takes_from(cx: &EraCtx, base: &Menu) -> (Vec<Option<Take>>, Vec<Option<Offer>>) {
    let mut h = base.clone();
    crate::tasks::hand_pass(cx, &mut h);
    takes(cx, &h)
}

/// What the machines take of every row in the context's year (None: a row the rule does not read, or
/// one where nothing is held), on the menu after the hand pass (`m`), with the offers it priced.
pub fn takes(cx: &EraCtx, m: &Menu) -> (Vec<Option<Take>>, Vec<Option<Offer>>) {
    let rule = tasks_rule::rule();
    let table = machines::table();
    let of_ = offers(cx, m);
    let mut out = vec![None; m.rows.len()];
    if of_.iter().all(|o| o.is_none()) {
        return (out, of_);
    }
    let w = month_h(cx.year);
    let per_place: Vec<AtPlace> = PLACES.iter().map(|pl| at_place(cx.s, &rule, &table, &of_, w, pl)).collect();
    if per_place.iter().all(|a| a.machine.iter().all(|x| x.is_none())) {
        return (out, of_);
    }
    let of = kinds::of_menu(m, cx.d, cx.pr);
    let sp = crate::tasks::split_with(cx, m, &of);
    let ks = kinds::all();
    for (r, s) in sp.iter().enumerate() {
        let Some(k) = s.kind else { continue };
        // a plant product's way in is a price, not a process: plant's pass sets its hours whole
        if !through_rule(&ks[k]) || (m.rows[r].class == "plant" && m.rows[r].name.ends_with(crate::plant::WAY_IN)) {
            continue;
        }
        let pi = PLACES.iter().position(|p| *p == place_of(&ks[k])).unwrap();
        let AtPlace { machine: um, qeff, parts: ps } = &per_place[pi];
        if ps.iter().all(|p| tasks_rule::target(p) <= 0.0) {
            continue;
        }
        let hand = hand_hours(s.split, m.rows[r].labour);
        let sh: [f64; K] = std::array::from_fn(|c| hand[c] / w);
        let h = tasks_rule::hold(&rule, &sh, ps, qeff);
        if h.held.iter().all(|x| *x <= 0.0) {
            continue;
        }
        let mut t = Take { hand, held: h.held, machines: Vec::new(), minders_h: 0.0, interest_h: 0.0 };
        for (u, &n) in h.machines.iter().enumerate() {
            if n <= 0.0 {
                continue;
            }
            let i = um[u].expect("a use that holds tasks has a machine");
            let o = of_[i].as_ref().unwrap();
            t.machines.push((i, n));
            t.minders_h += n * o.minders * w;
            t.interest_h += n * o.interest_h;
        }
        out[r] = Some(t);
    }
    (out, of_)
}

/// The rows of the machines' own chain. The recursion prices from nothing upward: a good is priced once some
/// allowed row of it has every input priced. On the menu without machines each good is first priced by one row,
/// its first row, whose inputs were all priced before it. The chain is the first rows of the goods the offered
/// machines are made of or run on, of the goods those rows take, and so on down. These rows take their
/// machines' run and wear as hours at the decade before's prices (the same cost), so that the machines' goods
/// are priced in the year as on the menu without machines, and every other row may take them as goods. Without
/// it a good whose every row takes a machine made or run with that good could never be priced (a crane's steam
/// needs cast iron, cast iron a furnace's lining, the lining firestone, and the quarry dressing firestone takes
/// the crane). See docs/designs/matter-labour.md, "The machines' own chain".
pub fn own_chain(cx: &EraCtx, m: &Menu, offers: &[Option<Offer>]) -> Vec<bool> {
    let allowed = m.allowed(cx.cap);
    let n = m.goods.len();
    // each good's first row, in the recursion's order of sweeps over the rows
    let mut first: Vec<Option<usize>> = vec![None; n];
    loop {
        let mut changed = false;
        for (ri, row) in m.rows.iter().enumerate() {
            if !allowed[ri] {
                continue;
            }
            for &(j, q) in &row.outs {
                if first[j].is_some() || q <= row.in_of(j) {
                    continue;
                }
                if row.ins.iter().all(|&(g, _)| g == j || first[g].is_some()) {
                    first[j] = Some(ri);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut seen = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    for o in offers.iter().flatten() {
        for g in o.run.iter().map(|x| x.0).chain(std::iter::once(o.good)) {
            if !seen[g] {
                seen[g] = true;
                stack.push(g);
            }
        }
    }
    // under p.era.plant, plant's pass (after this one) gives a billed row its plant product: the product's maker
    // is then of the chain too, so that the chain stays priced from nothing upward
    let bills = if cx.s.plant { Some(cx.carry.plant.bills_for(cx, m)) } else { None };
    let mut rows = vec![false; m.rows.len()];
    let mut todo: Vec<usize> = Vec::new();
    loop {
        if let Some(g) = stack.pop() {
            if let Some(ri) = first[g] {
                todo.push(ri);
            }
        } else if todo.is_empty() {
            break;
        }
        while let Some(ri) = todo.pop() {
            if rows[ri] {
                continue;
            }
            rows[ri] = true;
            for &(h, _) in &m.rows[ri].ins {
                if !seen[h] {
                    seen[h] = true;
                    stack.push(h);
                }
            }
            if let Some(crate::plant::Plan::Billed(b)) = bills.as_ref().and_then(|rb| rb.plan.get(ri)) {
                seen[b.prod] = true;
                todo.push(b.maker);
            }
        }
    }
    rows
}

/// The tasks pass of the year's menu, after the hand pass and before plant's: in each `schedule` row where
/// the machines hold tasks, its labour becomes the hours not held plus the minders and the interest, and the
/// machines' run and wear join its inputs (in the rows of the machines' own chain, as hours at the decade
/// before's prices: `own_chain`). It changes hours and inputs only. What it took is left for the carry.
pub fn tasks_pass(cx: &EraCtx, m: &mut Menu) {
    let (ts, of_) = takes(cx, m);
    let chain = if ts.iter().any(|t| t.is_some()) { own_chain(cx, m, &of_) } else { vec![false; m.rows.len()] };
    let mut took: Vec<Took> = Vec::new();
    for (r, (row, t)) in m.rows.iter_mut().zip(&ts).enumerate() {
        let Some(t) = t else { continue };
        row.labour = t.labour();
        for &(i, n) in &t.machines {
            let o = of_[i].as_ref().unwrap();
            took.push(Took { row: r, machine: i, n, chain: chain[r] });
            if chain[r] {
                row.labour += n * (o.run_h + o.wear * o.value_h);
                continue;
            }
            let mut add = |g: usize, q: f64| {
                if q <= 0.0 {
                    return;
                }
                match row.ins.iter_mut().find(|x| x.0 == g) {
                    Some(x) => x.1 += q,
                    None => row.ins.push((g, q)),
                }
            };
            for &(g, q) in &o.run {
                add(g, n * q);
            }
            add(o.good, n * o.wear);
        }
    }
    if let Ok(mut l) = cx.carry.labour.took.lock() {
        *l = Some((cx.year, took));
    }
}

/// Machines standing for a year's activities `x`, by machine of the table, from what the pass took (row,
/// machine, machine-months for a unit of the row's activity): machine-months a year over twelve. A rented
/// machine stands nowhere.
pub fn standing(took: &[Took], x: &[f64]) -> Vec<f64> {
    let table = machines::table();
    let mut out = vec![0.0; table.len()];
    for t in took {
        let xr = x.get(t.row).copied().unwrap_or(0.0);
        if xr.is_finite() && xr > 0.0 && !table[t.machine].rented {
            out[t.machine] += xr * t.n / 12.0;
        }
    }
    out
}

/// What the pass took of one row: machine-months of one machine (by its index in the table) for a unit of the
/// row's activity, and whether the row is of the machines' own chain (run and wear taken as hours).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Took {
    pub row: usize,
    pub machine: usize,
    pub n: f64,
    pub chain: bool,
}

/// What one decade's carry bought.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bought {
    pub year: i32,
    /// machines at work this decade, and the new ones its growth needs, by machine of the table
    pub at_work: Vec<f64>,
    pub new: Vec<f64>,
}

/// Labour's part of the carry: machines bought as mechanisation grows. Plant's accounting: what stands at a
/// decade's start is S; the decade works X; the machines in use are renewed through the wear the rows take,
/// so the carry adds only growth, max(0, X - S), built over the next decade's years; what stands idle wears
/// 1/life a year with nothing renewing it. So S' = X + max(0, S - X) (1 - 1/life)^10. The first decade
/// starts with what it needs. A machine not offered is taken by no row, so none of it is demanded.
#[derive(Clone, Debug, Default)]
pub struct Carry {
    /// what the pass took in its last year, (year, [(row, machine, machine-months a unit)]): left by the pass
    /// through the carry's snapshot it is given, which shares this with the carry the run tells after the year
    pub took: Arc<Mutex<Option<(i32, Vec<Took>)>>>,
    /// machines standing by machine of the table, after the last decade told (empty before the first)
    pub standing: Vec<f64>,
    /// the demand to add to each year of the next decade, by good (empty: none)
    pub pending: Vec<f64>,
    pub log: Vec<Bought>,
}

impl Carry {
    /// New machines for growth, as demand by good, or None.
    pub fn extra_demand(&self, cx: &EraCtx, m: &Menu) -> Option<Vec<f64>> {
        let _ = (cx, m);
        if self.pending.iter().any(|&x| x > 0.0) { Some(self.pending.clone()) } else { None }
    }

    /// Told what the year did.
    pub fn after_year(&mut self, cx: &EraCtx, m: &Menu, s: &Solve) {
        let took = cx.carry.labour.took.lock().ok().and_then(|l| l.clone()).filter(|t| t.0 == cx.year).map(|t| t.1).unwrap_or_default();
        self.after_year_with(cx.year, m, &took, &s.x);
    }

    /// Told a decade's activities `x` on its year's menu `m`, and what the pass took that year.
    pub fn after_year_with(&mut self, year: i32, m: &Menu, took: &[Took], x: &[f64]) {
        let table = machines::table();
        let at_work = standing(took, x);
        let first = self.standing.is_empty();
        if first {
            self.standing = vec![0.0; table.len()];
        }
        let mut pending = vec![0.0; m.goods.len()];
        let mut new = vec![0.0; table.len()];
        for (i, mc) in table.iter().enumerate() {
            let (xi, s) = (at_work[i], self.standing[i]);
            new[i] = if first { 0.0 } else { (xi - s).max(0.0) };
            let keep = if mc.life >= 1.0 { (1.0 - 1.0 / mc.life).powf(crate::plant::YEARS_A_DECADE) } else { 0.0 };
            self.standing[i] = xi + (s - xi).max(0.0) * keep;
            if new[i] > 0.0 {
                if let Some(g) = m.good(&mc.product()) {
                    pending[g] += new[i] / crate::plant::YEARS_A_DECADE;
                }
            }
        }
        self.pending = pending;
        self.log.push(Bought { year, at_work, new });
    }
}
