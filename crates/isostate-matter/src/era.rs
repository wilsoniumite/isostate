//! The era's hooks for the route's mends (docs/designs/matter-era.md at v0.6.0): the switches, the year's menu,
//! the rows written at build time, the carry from decade to decade, a step's prices through the year's
//! menu, and the reach. Every switch is off by default, and with every switch off nothing here changes
//! a number: the run solves the menu it was given, uncopied.
//!
//! The contract, which the mends' modules fill (each a stub until its owner does):
//!
//! - **The switches** (`EraSettings`, held as `principles::Settings.era` and `history::Opts.era`), each
//!   set by `--set p.era.NAME=V`, any V but 0 meaning on: `hand` (each row's hand hours by class, the
//!   hand pass), `tasks` (machines take tasks by the game's rule; it implies `hand`), `plant` (plant as
//!   goods with a life), `carting` (carting from the pit, pipelines), `back` (carriage's journey back),
//!   `reach` (how deep a shaft and a well go in each era) and `drilling` (wells drilled by the methods of
//!   their time); `warmth` (a home's hearths, warmth's level from the winter, firewood: warmth.rs, with
//!   `warmth_end` for the ends of its estimates, and `warmth_air` for the heat lost in a room's air); `coalprep` (coal's
//!   own preparation: coalprep.rs). And
//!   `r`, the rate of interest on plant, 0.06, the core's `rail_hurdle`: passed in here and written
//!   nowhere else.
//! - **`EraCtx`**, what every pass is given: the year (or the step), the capability, the world's data,
//!   the menu's principles, the switches, the decade before's prices, rents and activities (`Before`),
//!   and the carry's state. At a step, and at a run's first decade, a first pricing of the same year
//!   with every switch off stands for the decade before; a step has no activities (`Before.x` is None).
//! - **`menu_at`**, the year's menu: a copy of the menu with each switched-on pass applied, in a fixed
//!   order: the hand pass (`tasks::hand_pass`, under hand or tasks), then the tasks pass
//!   (`labour::tasks_pass`, under tasks), then the plant pass (`plant::year_pass`). A pass changes rows'
//!   hours and inputs only; it never adds a good or a row, so indices hold from year to year. With no
//!   pass on it returns the menu itself, borrowed.
//! - **Charges that are a price only** (interest above all) enter the year's menu as hours, in a row's
//!   `labour` or `plant`, so that the recursion, the programme and the books all see one number.
//! - **`build`**, called once at the end of `principles::extend`, after `needs::write`: the rows written
//!   at build time, each only when its switch is on, in this order: carting's (`carting::build`: leads,
//!   pipelines and the journey back, under carting or back), drilling's (`drilling::build`), warmth's
//!   (`warmth::build`), farms' (`farms::build`), then plant's
//!   (`plant::build`, last, so that it sees every row it may charge). Stage 3's goods are written after
//!   it, by `inventions::extend`, so no build-time row can name an invention.
//! - **The carry** (`Carry`), threaded through `history::run_with`: before each decade's solve its
//!   `extra_demand` adds to the year's demand, and after the solve `after_year` is told what the year
//!   did. It sums two parts, plant's (installed plant) and labour's (machines bought as mechanisation
//!   grows). What the carry can see, and when: its `extra_demand` sees the decade before only (`Before`,
//!   and what `after_year` kept); the year's own activities reach it in `after_year`, after the year is
//!   solved, so they can move the next decade's demand and never their own. New plant that a decade's
//!   growth needs is therefore built in the decade after: one decade late.
//! - **A step's prices**, `step_prices`, beside `principles::prices` (which stays era-off): the step's
//!   first pricing with every switch off, then the year's menu at those prices, priced again until no
//!   price moves by more than 1e-6 of itself (a fixed point, for a charge that hangs on prices, such as
//!   interest), at most 50 rounds. Both numbers are settings of the method, not facts.
//! - **The reach**: `history::capability_with` and `step_capability` ask `reach::limit` under `reach`.
//!   `Req.depth_m` and `Req.dug` say how deep a row works and whether it is sunk, dug open or drilled;
//!   `Capability.deepest_m` and `deepest_well_m`, infinite by default, are what `allows` reads.
//!
//! The stubs and their owners: `hauling` (haul hours, matter-haul), `tending` (tend, clerk and judge,
//! matter-tend), `tasks` (the split by class and the hand pass, matter-tend), `plant_bills` (the bills,
//! matter-plant-bills), `plant` (the plant's build, pass and carry, matter-plant), `carting` (carting,
//! pipelines and the way back, matter-carting), `reach` and `drilling` (matter-depth), `labour` (the
//! tasks pass and its carry, matter-labour). Every row's kind of process is `kinds.rs`'s.

use std::borrow::Cow;

use crate::capability::Capability;
use crate::history::Solve;
use crate::menu::Menu;
use crate::principles::{Ctx, Principles};
use crate::solve::{self, Joint, Prices};
use crate::Data;

/// The era's switches, every one off, and the rate on plant.
#[derive(Clone, Debug, PartialEq)]
pub struct EraSettings {
    /// each row's hand hours by class, and a schedule row's labour their sum (the hand pass)
    pub hand: bool,
    /// machines take tasks by the game's copied rule (the tasks pass); on, it turns hand on too
    pub tasks: bool,
    /// plant as a product with a life, its interest as hours, and the carry of what is built
    pub plant: bool,
    /// mined goods carted from the pit to the works or to water; oil and gas paying their pipelines
    pub carting: bool,
    /// carriage paying for its journey back
    pub back: bool,
    /// the deepest a shaft, a pit and a well may go in each era
    pub reach: bool,
    /// wells drilled by the methods of their time
    pub drilling: bool,
    /// the tending machines (the uses behind the game's `tasks.tending`: the moving line, the automatic
    /// machine, the robot, the line that runs itself) may take tasks under `tasks`. Off, as the game's own
    /// switch stands off under the game's rules (docs/rules/tending.md at the tag v0.6.0, "Why it stands off"), so that matter
    /// runs the rule the game runs; read by labour.rs only
    pub tending: bool,
    /// every use's quality is read from its ladder (the game's `rungs`, copied into data/task_rule.toml),
    /// each rung whole from its idea's year in its data/abroad_history.toml (the game's until 17 December 2026), in place of `pace` and
    /// `cap`; and the uses the game lays only under its `tasks.rungs` (the pit's haulage and minding) are
    /// offered. On, it turns tasks and hand on too. Read only inside the tasks pass (labour.rs), so with
    /// tasks off it does nothing. The world's frontier: history's rulers are averages that lagged it
    pub rungs: bool,
    /// a home's warmth and cooking on its own hearth, warmth's level read from the winter, and firewood's numbers
    /// (warmth.rs, data/warmth.toml): written at build time, and warmth's demand read in `history::solve_year`
    pub warmth: bool,
    /// which value warmth.rs runs each estimate of data/warmth.toml at: -1 the end of its range that burns least
    /// fuel, 0 the value it is run at (the default), 1 the end that burns most; read by warmth.rs alone
    pub warmth_end: f64,
    /// a home's air as well as its walls: the heat lost in the air a room draws in, by its hearth's air changes an hour
    /// and the house's ceiling by era (warmth.rs, data/warmth.toml); written at build time, and on turns warmth on
    pub warmth_air: bool,
    /// farm size and machines that come whole: tillage by each size of holding, by its horses, its own steam set
    /// or a contractor's (farms.rs); written at build time only
    pub farms: bool,
    /// coal's own preparation: coal burnt as it comes from the pit, screened for a home's hearth and washed for the coke
    /// oven by the ways of their time (coalprep.rs, data/coalprep.toml); written at build time only
    pub coalprep: bool,
    /// the rate of interest on plant, a year: the core's `rail_hurdle` (crates/isostate-core/src/params.rs),
    /// passed in here and written nowhere else in matter (the core's other rate, `hurdle`, is 0.12)
    pub r: f64,
}

impl Default for EraSettings {
    fn default() -> EraSettings {
        EraSettings { hand: false, tasks: false, plant: false, carting: false, back: false, reach: false, drilling: false, tending: false, rungs: false, warmth: false, warmth_end: 0.0, warmth_air: false, farms: false, coalprep: false, r: 0.06 }
    }
}

impl EraSettings {
    /// Set one by its name after `p.era.`: a switch is on for any value but nought; `r` takes the value.
    pub fn set(&mut self, name: &str, v: f64) -> Result<(), String> {
        let on = v != 0.0;
        match name {
            "hand" => self.hand = on,
            "tasks" => {
                self.tasks = on;
                if on {
                    self.hand = true;
                }
            }
            "plant" => self.plant = on,
            "carting" => self.carting = on,
            "back" => self.back = on,
            "reach" => self.reach = on,
            "drilling" => self.drilling = on,
            "tending" => self.tending = on,
            "rungs" => {
                self.rungs = on;
                if on {
                    self.tasks = true;
                    self.hand = true;
                }
            }
            "warmth" => self.warmth = on,
            "warmth_end" => self.warmth_end = v,
            "warmth_air" => {
                self.warmth_air = on;
                if on {
                    self.warmth = true;
                }
            }
            "farms" => self.farms = on,
            "coalprep" => self.coalprep = on,
            "r" => self.r = v,
            _ => return Err(format!("no setting p.era.{name}")),
        }
        Ok(())
    }

    /// Is the hand pass on? (tasks implies hand)
    pub fn hand_on(&self) -> bool {
        self.hand || self.tasks
    }

    /// Does the year's menu differ from the menu (some pass on)?
    pub fn passes(&self) -> bool {
        self.hand_on() || self.plant
    }

    /// Does the run need the world's data and the carry (`history::run_with`)? Only the passes and the
    /// carry do; the reach is read through the capability, and the build's rows are in the menu.
    pub fn needs_world(&self) -> bool {
        self.passes()
    }

    /// Does `build` write anything?
    pub fn builds(&self) -> bool {
        self.plant || self.carting || self.back || self.drilling || self.warmth || self.farms || self.coalprep
    }

    /// The same switches for what is written at build time (a menu built with these serves a run with those).
    pub fn builds_as(&self, o: &EraSettings) -> bool {
        self.plant == o.plant && self.carting == o.carting && self.back == o.back && self.drilling == o.drilling && self.farms == o.farms && self.coalprep == o.coalprep
            && self.warmth == o.warmth && (!self.warmth || (self.warmth_end == o.warmth_end && self.warmth_air == o.warmth_air))
    }

    /// Any switch on at all?
    pub fn any(&self) -> bool {
        self.passes() || self.builds() || self.reach
    }
}

/// The decade before, as a pass sees it: its prices (by good), its rents (by site) and its activities
/// (by row; None at a step, which has none).
#[derive(Clone, Debug)]
pub struct Before {
    pub p: Vec<f64>,
    pub rent: Vec<f64>,
    pub x: Option<Vec<f64>>,
}

impl Before {
    /// A solved decade as the next decade's decade before.
    pub fn from_solve(s: &Solve) -> Before {
        Before { p: s.p.p.clone(), rent: s.rent.clone(), x: Some(s.x.clone()) }
    }

    /// A step's stand-in for the decade before: its first pricing with every switch off, at the
    /// settings' rents (`principles::prices`), and no activities.
    pub fn at_step(m: &Menu, pr: &Principles, cap: &Capability) -> Before {
        let p = crate::principles::prices(m, &pr.settings, cap);
        Before { p: p.p, rent: crate::principles::rents(m, &pr.settings), x: None }
    }
}

/// What the run carries from decade to decade: plant's part (installed plant) and labour's (machines).
#[derive(Clone, Debug, Default)]
pub struct Carry {
    pub plant: crate::plant::Carry,
    pub labour: crate::labour::Carry,
}

impl Carry {
    /// Demand the carry adds to a year's own, by good (new plant and machines for growth), or None. It
    /// sees the decade before only (see the module's head).
    pub fn extra_demand(&self, cx: &EraCtx, m: &Menu) -> Option<Vec<f64>> {
        let mut parts = Vec::new();
        if cx.s.plant {
            parts.extend(self.plant.extra_demand(cx, m));
        }
        if cx.s.tasks {
            parts.extend(self.labour.extra_demand(cx, m));
        }
        let mut it = parts.into_iter();
        let mut sum = it.next()?;
        for p in it {
            for (a, b) in sum.iter_mut().zip(&p) {
                *a += b;
            }
        }
        Some(sum)
    }

    /// Told what the year did, once it is solved (its activities, prices and rents in `s`).
    pub fn after_year(&mut self, cx: &EraCtx, m: &Menu, s: &Solve) {
        if cx.s.plant {
            self.plant.after_year(cx, m, s);
        }
        if cx.s.tasks {
            self.labour.after_year(cx, m, s);
        }
    }
}

/// What every pass of the year's menu is given.
pub struct EraCtx<'a> {
    /// the decade's year; at a step, the step's year (its name), or 9999 for a step not named by a year
    pub year: i32,
    pub at_step: bool,
    pub cap: &'a Capability,
    pub d: &'a Data,
    pub pr: &'a Principles,
    pub s: &'a EraSettings,
    pub before: &'a Before,
    pub carry: &'a Carry,
}

/// The year's menu: `m` with each switched-on pass applied in the fixed order (hand, tasks, plant). Hours
/// and inputs change, never goods or rows. With no pass on, `m` itself.
pub fn menu_at<'m>(m: &'m Menu, cx: &EraCtx) -> Cow<'m, Menu> {
    if !cx.s.passes() {
        return Cow::Borrowed(m);
    }
    let mut y = m.clone();
    if cx.s.hand_on() {
        crate::tasks::hand_pass(cx, &mut y);
    }
    if cx.s.tasks {
        crate::labour::tasks_pass(cx, &mut y);
    }
    if cx.s.plant {
        crate::plant::year_pass(cx, &mut y);
    }
    debug_assert!(y.rows.len() == m.rows.len() && y.goods.len() == m.goods.len(), "a pass of the year's menu added a row or a good");
    Cow::Owned(y)
}

/// The rows written at build time, each only when its switch is on: carting's, drilling's, warmth's, farms', coal's
/// preparation's, then plant's.
/// Called once, at the end of `principles::extend`; stage 3's goods are written after it.
pub fn build(c: &mut Ctx) {
    let s = c.s().era.clone();
    if !s.builds() {
        return;
    }
    if s.carting || s.back {
        crate::carting::build(c);
    }
    if s.drilling {
        crate::drilling::build(c);
    }
    // the hearths before plant's, so that plant sees them
    if s.warmth {
        crate::warmth::build(c);
    }
    if s.farms {
        crate::farms::build(c);
    }
    // coal's preparation after the hearths (it gives a home's coal hearth its screened coal) and before plant
    if s.coalprep {
        crate::coalprep::build(c);
    }
    if s.plant {
        crate::plant::build(c);
    }
}

/// Lay the era's reach on a capability: under `p.era.reach`, reach.rs's deepest shaft and well for the
/// year (None: a capability named by no year); otherwise nothing, and both stay infinite.
pub fn reach_at(cap: &mut Capability, year: Option<i32>, s: &EraSettings) {
    if s.reach {
        crate::reach::limit(cap, year, s);
    }
}

/// A step's capability with the era's reach, the step's year read from its name ("1750" ... "2000").
pub fn step_capability(mut cap: Capability, s: &EraSettings) -> Capability {
    let y = cap.name.parse::<i32>().ok();
    reach_at(&mut cap, y, s);
    cap
}

/// A step's prices through the year's menu (see `step_prices`).
pub struct AtStep<'m> {
    /// the step's menu: `m` itself with every pass off
    pub menu: Cow<'m, Menu>,
    pub p: Prices,
    /// pricings after the first, and whether the last moved no price by more than `STEP_TOL`
    pub rounds: usize,
    pub settled: bool,
}

/// The fixed point of a step's prices: no price moves by more than this share of itself (a setting of the
/// method, not a fact).
pub const STEP_TOL: f64 = 1e-6;
/// At most this many pricings of a step's menu after the first (a setting of the method).
pub const STEP_ROUNDS: usize = 50;

/// A step's prices through the year's menu, beside `principles::prices` (which stays era-off): the step's
/// first pricing with every switch off stands for the decade before; the step's menu is priced at it, and
/// priced again at its own prices until none moves by more than `STEP_TOL` of itself. The switches and
/// the rents are the menu's own settings (`pr.settings`). With no pass on, `principles::prices` itself.
pub fn step_prices<'m>(m: &'m Menu, d: &Data, pr: &Principles, cap: &Capability) -> AtStep<'m> {
    let s = &pr.settings.era;
    if !s.passes() {
        return AtStep { menu: Cow::Borrowed(m), p: crate::principles::prices(m, &pr.settings, cap), rounds: 0, settled: true };
    }
    let year = cap.name.parse::<i32>().unwrap_or(9999);
    let carry = Carry::default();
    let rents = crate::principles::rents(m, &pr.settings);
    let mut before = Before::at_step(m, pr, cap);
    let mut rounds = 0;
    loop {
        let cx = EraCtx { year, at_step: true, cap, d, pr, s, before: &before, carry: &carry };
        let ym = menu_at(m, &cx);
        let allowed = ym.allowed(cap);
        let p = solve::recursion(&ym, &allowed, Joint::Whole, &rents, 50_000);
        let moved = p.p.iter().zip(&before.p).any(|(a, b)| {
            if a.is_finite() && b.is_finite() { (a - b).abs() > STEP_TOL * a.abs().max(b.abs()) } else { a.is_finite() != b.is_finite() }
        });
        rounds += 1;
        if !moved || rounds >= STEP_ROUNDS {
            let ym = ym.into_owned();
            return AtStep { menu: Cow::Owned(ym), p, rounds, settled: !moved };
        }
        before = Before { p: p.p.clone(), rent: rents.clone(), x: None };
    }
}
