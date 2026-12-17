//! The game's tasks rule, copied (docs/designs/matter-labour.md, "The tasks rule, copied").
//!
//! The core lets machines take a works' hours class by class: every hour is of
//! one of five classes (haul, tend, clerk, judge and presence, which no machine
//! may take), and within a class the tasks run from the easiest for a machine
//! to the hardest. This module is that rule as pure functions, numbers in and
//! numbers out, so that matter can run it on its own hand hours and its own
//! machines, priced at its own prices. It is copied from the core
//! (`crates/isostate-core/src/tasks.rs`), never imported: matter does not
//! depend on the core crate. Each function names the core's function it copies,
//! and keeps the core's order of arithmetic, so that the two agree to the last
//! digit or nearly (the tests hold them to 1e-12 where they can).
//!
//! The numbers of the rule (the classes, the knots of each class's schedule,
//! and each use's `from`, `reach`, `pace`, `cap` and ladder) are the game's
//! calibration, copied from the game's `data/tasks.toml` into the crate's own
//! `data/task_rule.toml`. They are not a source, and nothing here is aimed at a
//! figure of history. What a machine's plant and running are made of, its
//! minders, its life and its scale are not copied: those were fitted to a first
//! share in the game, and matter's come from its own machines.
//!
//! **Static.** The rule here is the core's target and nothing that moves a
//! works toward it: no adoption over years (the core's `toward`), no orders
//! for plant and no fill, no discovery (`discover`, `found_after`, ideas, the
//! machines that come by sea), no ceiling on yield, no `freeze_from`. A row
//! here holds exactly its target, at once. Which uses are present, and how
//! long each has been known, is the caller's to say; the rate of return `r` is
//! passed in, never written here (the core has its `hurdle`, 0.12, where `r`
//! stands).
//!
//! Which tasks go through this rule and which are bought as work from muscle or
//! engines is a decision made in planning matter's route on 11 December 2026,
//! not the designer's own, and she may overrule it. This module is the rule only.

use serde::Deserialize;

/// The number of classes, and their names in the order every table keeps them (the core's `CLASSES`).
pub const K: usize = 5;
pub const CLASSES: [&str; K] = ["haul", "tend", "clerk", "judge", "presence"];
pub const HAUL: usize = 0;
pub const TEND: usize = 1;
pub const CLERK: usize = 2;
pub const JUDGE: usize = 3;
pub const PRESENCE: usize = 4;

/// A use of machines for a class of tasks: the game's numbers for it, copied.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    /// The game's name for it, which matter's machine that stands for it carries too.
    pub name: String,
    /// Its class, an index into `CLASSES`.
    pub class: usize,
    /// It holds nothing below task `from` of its class, nor above `reach`.
    pub from: f64,
    pub reach: f64,
    /// Its quality grows by `pace` a year from the year found, to `cap`; neither is given for a use the
    /// game lays only under its `tasks.rungs` (the pit's machines), which matter offers only under
    /// `p.era.rungs`, where neither is read.
    pub pace: Option<f64>,
    pub cap: Option<f64>,
    /// Its ladder of generations, copied from the game's `rungs` (idea and ceiling) with each idea's year
    /// from this crate's `data/abroad_history.toml`: read by `labour::quality` under `p.era.rungs` only.
    pub rungs: Vec<Rung>,
}

/// One generation of a use: the game's idea and ceiling, and the year history first used it.
#[derive(Clone, Debug, PartialEq)]
pub struct Rung {
    pub idea: String,
    pub ceiling: f64,
    pub year: i32,
}

/// A use's quality on its ladder in `year` (the core's `ladder::ceiling`, with every rung's know whole from
/// its year and nothing before it): `1 + sum over the rungs known of (ceiling - the ceiling before)`, the
/// first ceiling before being 1. The world's frontier, read as matter finds every machine in history's
/// year: history's own figures are averages that lagged it.
pub fn ladder_quality(rungs: &[Rung], year: i32) -> f64 {
    let (mut c, mut below) = (1.0, 1.0);
    for r in rungs {
        if year >= r.year {
            c += r.ceiling - below;
        }
        below = r.ceiling;
    }
    c
}

/// The rule's numbers: which classes are closed to machines, each open class's schedule, and the uses.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub closed: [bool; K],
    /// Each class's knots (task, worth): empty for a closed class.
    pub spread: [Vec<(f64, f64)>; K],
    pub uses: Vec<Use>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    tasks: RawTasks,
    #[serde(rename = "use", default)]
    uses: Vec<RawUse>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTasks {
    classes: Vec<String>,
    #[serde(default)]
    closed: Vec<String>,
    #[serde(default)]
    spread: std::collections::BTreeMap<String, Vec<[f64; 2]>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawUse {
    name: String,
    class: String,
    from: f64,
    reach: f64,
    #[serde(default)]
    pace: Option<f64>,
    #[serde(default)]
    cap: Option<f64>,
    #[serde(default)]
    rungs: Vec<RawRung>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRung {
    idea: String,
    ceiling: f64,
    year: i32,
}

/// The crate's copy of the game's rule (`data/task_rule.toml`).
pub fn rule() -> Rule {
    parse(include_str!("../data/task_rule.toml")).expect("data/task_rule.toml is valid")
}

/// The rule in `text`, refusing what the core's `table_from` refuses of these numbers
/// (`crates/isostate-core/src/tasks.rs`, `table_from`): classes that are not the five in order; a
/// closed class with knots, or a use in a closed class; knots fewer than two, the task not strictly
/// rising, a worth that falls or is not above nothing, or knots not running from task 0 to task 1;
/// `0 <= from < reach <= 1` broken; a cap below one. Two refusals are matter's own, since a name is
/// the key matter's machines are found by and a schedule is what every open class is read on: two
/// uses of one name, and an open class with no knots (the core would fail on it when first priced).
pub fn parse(text: &str) -> Result<Rule, String> {
    let raw: RawFile = toml::from_str(text).map_err(|e| format!("task rule: {e}"))?;
    if raw.tasks.classes != CLASSES {
        return Err(format!("task rule: the classes must be {CLASSES:?}"));
    }
    let class = |n: &str| CLASSES.iter().position(|c| *c == n).ok_or_else(|| format!("task rule: no class {n:?}"));
    let mut closed = [false; K];
    for n in &raw.tasks.closed {
        closed[class(n)?] = true;
    }
    let mut spread: [Vec<(f64, f64)>; K] = Default::default();
    for (n, knots) in &raw.tasks.spread {
        let k = class(n)?;
        if closed[k] {
            return Err(format!("task rule: the class {n:?} is closed and has no spread"));
        }
        if knots.len() < 2 || knots.windows(2).any(|w| !(w[1][0] > w[0][0] && w[1][1] >= w[0][1])) || knots.iter().any(|k| !(k[1] > 0.0)) {
            return Err(format!("task rule: the spread of {n:?} must be two knots or more, rising, every worth above nothing"));
        }
        if knots[0][0] != 0.0 || knots[knots.len() - 1][0] != 1.0 {
            return Err(format!("task rule: the spread of {n:?} must run from task 0 to task 1"));
        }
        spread[k] = knots.iter().map(|k| (k[0], k[1])).collect();
    }
    if let Some(k) = (0..K).find(|&k| !closed[k] && spread[k].is_empty()) {
        return Err(format!("task rule: the class {:?} is open and has no spread", CLASSES[k]));
    }
    let mut uses: Vec<Use> = Vec::new();
    for u in &raw.uses {
        if uses.iter().any(|v| v.name == u.name) {
            return Err(format!("task rule: two uses are called {:?}", u.name));
        }
        let k = class(&u.class)?;
        if closed[k] {
            return Err(format!("task rule: {:?} works in {:?}, which is closed to machines", u.name, u.class));
        }
        if !(0.0 <= u.from && u.from < u.reach && u.reach <= 1.0) || !u.cap.is_none_or(|c| c >= 1.0) {
            return Err(format!("task rule: {:?} needs 0 <= from < reach <= 1 and a cap of one or more", u.name));
        }
        if u.pace.is_some() != u.cap.is_some() {
            return Err(format!("task rule: {:?} has a pace or a cap and not both", u.name));
        }
        // a ladder never falls (the core's `ladder::resolve`)
        let mut below = 1.0;
        for r in &u.rungs {
            if !(r.ceiling >= below) {
                return Err(format!("task rule: {:?}: the rung {:?} has a ceiling of {}, below the {below} under it", u.name, r.idea, r.ceiling));
            }
            below = r.ceiling;
        }
        let rungs = u.rungs.iter().map(|r| Rung { idea: r.idea.clone(), ceiling: r.ceiling, year: r.year }).collect();
        uses.push(Use { name: u.name.clone(), class: k, from: u.from, reach: u.reach, pace: u.pace, cap: u.cap, rungs });
    }
    Ok(Rule { closed, spread, uses })
}

impl Rule {
    /// The use of this name, by index.
    pub fn find(&self, name: &str) -> Option<usize> {
        self.uses.iter().position(|u| u.name == name)
    }
}

// ---------------------------------------------------------------- the schedule

/// Machine units a hand is worth at task `z` of a class with these knots (the core's `worth`).
pub fn worth(kn: &[(f64, f64)], z: f64) -> f64 {
    let z = z.clamp(0.0, 1.0);
    for w in kn.windows(2) {
        let ((z0, v0), (z1, v1)) = (w[0], w[1]);
        if z <= z1 {
            return v0 * (v1 / v0).powf((z - z0) / (z1 - z0));
        }
    }
    kn[kn.len() - 1].1
}

/// Machine units that hold the tasks from `a` to `b` for a worker-month of the class: the schedule
/// summed over that part (the core's `units`). For two knots `lo` and `hi`,
/// `lo * ((hi/lo)^b - (hi/lo)^a) / ln(hi/lo)`.
pub fn units(kn: &[(f64, f64)], a: f64, b: f64) -> f64 {
    let (a, b) = (a.clamp(0.0, 1.0), b.clamp(0.0, 1.0));
    if b <= a {
        return 0.0;
    }
    let mut sum = 0.0;
    for w in kn.windows(2) {
        let ((z0, v0), (z1, v1)) = (w[0], w[1]);
        let (s, e) = (a.max(z0), b.min(z1));
        if e <= s {
            continue;
        }
        let (d, r) = (z1 - z0, (v1 / v0).ln());
        sum += if r.abs() < 1e-12 { v0 * (e - s) } else { v0 * d / r * ((r * (e - z0) / d).exp() - (r * (s - z0) / d).exp()) };
    }
    sum
}

/// The share of the class at which a hand is worth `ratio` units (the core's `share_at`): every task
/// below it is cheaper done by a machine whose unit costs a wage over `ratio`.
pub fn share_at(kn: &[(f64, f64)], ratio: f64) -> f64 {
    if !(ratio > kn[0].1) {
        return 0.0;
    }
    for w in kn.windows(2) {
        let ((z0, v0), (z1, v1)) = (w[0], w[1]);
        if ratio <= v1 {
            return if v1 > v0 { z0 + (z1 - z0) * (ratio / v0).ln() / (v1 / v0).ln() } else { z1 };
        }
    }
    1.0
}

// ---------------------------------------------------------------- a unit and its cost

/// A use's quality `years` after the year it was found (0 in that year): `(1 + pace)^years`, held to
/// `cap` (the core's turn of the year, in `close_year`). The core counts whole years; any number may
/// be passed here.
pub fn quality(pace: f64, cap: f64, years: f64) -> f64 {
    (1.0 + pace).powf(years).min(cap)
}

/// A unit's effective quality: what one machine does, over everything it takes scaled (the core's
/// `qeff`: quality times the dial over the use's scale). Each is the caller's.
pub fn qeff(quality: f64, dial: f64, scale: f64) -> f64 {
    quality * dial / scale
}

/// What a unit of a use costs a month (the core's `end_month`, where `r` is its `hurdle`):
/// `((r + 1/life) / 12 * plant + run + minders * w) / qeff`. `plant` is the value of one machine's
/// plant and `run` of its goods a month, at the caller's prices; `w` is a worker-month's wage in the
/// same numeraire (208 hours in matter's, `haul::HOURS_A_MONTH`); `minders` are worker-months a month
/// for one machine. The return `r` a year is passed in, never a constant here. A use with no plant
/// (rented) costs its run and minders alone, whatever its life.
pub fn unit_cost(r: f64, life: f64, plant: f64, run: f64, minders: f64, w: f64, qeff: f64) -> f64 {
    ((r + 1.0 / life) / 12.0 * plant + run + minders * w) / qeff
}

/// The share of its class a use would hold alone at wage `w` and unit cost `c` (the core's
/// `end_month`): where `w / c` falls on the class's schedule, kept between the use's `from` and
/// `reach`.
pub fn share(rule: &Rule, u: usize, w: f64, c: f64) -> f64 {
    let us = &rule.uses[u];
    share_at(&rule.spread[us.class], w / c).clamp(us.from, us.reach)
}

// ---------------------------------------------------------------- the parts and the machines

/// A use's part of its class: the use, and the tasks from `a` to `b` it holds (`a == b` where it
/// holds nothing).
pub type Part = (usize, f64, f64);

/// The uses of class `k` that `admitted` lets in, cheapest first, each with the part it holds (the
/// core's `work_out_parts`): the cheapest from its `from` to its share, the next from the top so far
/// or its own `from`, whichever is higher, up to its share, and so on. `cost[u]` is each use's unit
/// cost (`unit_cost`); a use whose cost is not a finite number is not priced and is left out, as is
/// every use when the wage is not above nothing. A use that holds nothing stays in the list with a
/// part of no width. Ties keep the uses' order in the file.
pub fn parts(rule: &Rule, k: usize, w: f64, cost: &[f64], admitted: &dyn Fn(usize) -> bool) -> Vec<Part> {
    if !(w > 0.0) {
        return Vec::new();
    }
    let mut us: Vec<usize> = (0..rule.uses.len()).filter(|&u| rule.uses[u].class == k && admitted(u) && cost[u].is_finite()).collect();
    us.sort_by(|&a, &b| cost[a].total_cmp(&cost[b]));
    let mut top = 0.0f64;
    us.into_iter()
        .map(|u| {
            let a = top.max(rule.uses[u].from);
            let b = share(rule, u, w, cost[u]).max(a);
            top = top.max(b);
            (u, a, b)
        })
        .collect()
}

/// `parts` for every class.
pub fn all_parts(rule: &Rule, w: f64, cost: &[f64], admitted: &dyn Fn(usize) -> bool) -> [Vec<Part>; K] {
    std::array::from_fn(|k| parts(rule, k, w, cost, admitted))
}

/// The target of a class: the highest top of its parts (the core's town target), 0 where none.
pub fn target(ps: &[Part]) -> f64 {
    ps.iter().map(|p| p.2).fold(0.0, f64::max)
}

/// What the machines hold for a worker-month by hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// Machines of each use, by the rule's index.
    pub machines: Vec<f64>,
    /// The part of each class held.
    pub held: [f64; K],
}

/// The machines of each use needed for a worker-month by hand of a row whose class shares are `sh`,
/// held to the target, and the part of each class held (the core's `hold`): for each class and
/// each part, `sh[k] * units(knots, a, b) / qeff[u]`. `qeff[u]` is each use's effective quality
/// (`qeff`). Everything is linear in `sh`, so a row's hand worker-months by class may stand for its
/// shares, and the machines are then for the whole row.
///
/// The core's `above_top` is left out, and why: it names whose machines hold what a works holds above
/// its town's target, a works that has not yet fallen back. Here a row holds exactly its target, the
/// top of the class's last part, so nothing lies above it. Where nothing is held the core returns no
/// answer and leaves its sums as they were; here the machines are nothing and the held parts nought,
/// which `hands_left` reads the same way.
pub fn hold(rule: &Rule, sh: &[f64; K], ps: &[Vec<Part>; K], qeff: &[f64]) -> Held {
    let mut machines = vec![0.0; rule.uses.len()];
    let mut held = [0.0; K];
    for k in 0..K {
        // the row holds its target, the top of the last part: x in the core's `hold`
        let x = target(&ps[k]);
        if x <= 0.0 || sh[k] == 0.0 {
            continue;
        }
        for &(u, a, b) in &ps[k] {
            let e = b.min(x);
            if e > a {
                held[k] += e - a;
                machines[u] += sh[k] * units(&rule.spread[k], a, e) / qeff[u];
            }
        }
    }
    Held { machines, held }
}

/// The hands left for a worker-month by hand of a row whose class shares are `sh` (the core's
/// `adjust`): the work machines do not hold, `sum of sh[k] * (1 - held[k])`, plus the machines times
/// their minders, `minders[u]` worker-months a month for one machine of use `u`.
pub fn hands_left(sh: &[f64; K], h: &Held, minders: &[f64]) -> f64 {
    let mut factor: f64 = (0..K).map(|k| sh[k] * (1.0 - h.held[k])).sum();
    for (u, &n) in h.machines.iter().enumerate().filter(|(_, n)| **n > 0.0) {
        factor += n * minders[u];
    }
    factor
}
