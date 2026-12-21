//! The year's turn timed, step by step, to stderr (step 4 of the order toward
//! a stable core, "knowledge and the clock", stage 0).
//!
//! Off unless the environment variable `ISOSTATE_TURN_TIMES` is set to
//! anything but `0` or nothing. Then each recorded year prints one line to
//! stderr, and each run's end one more with the run's totals:
//!
//! ```text
//! turn 1850: 0.231 s = months 0.140 + year's end 0.091; review 0.010 (4.3%), entry ...
//! ```
//!
//! What is timed is wall time (`std::time::Instant`), so on a busy machine the
//! seconds swell; the shares of the year move less. The steps are those the
//! later stages of step 4 change or read: the works' review and entry, the
//! count of works of each trade near every square (`same_counts`, timed once
//! more on its own after `firms::update_productivity` makes it, since a review
//! by month would make it twelve times a year), the cost graph and paths
//! (`land::update_transport`, every call of the year, the founding of towns'
//! trials among them), and the railways' planning (`railways::plan`). Two
//! broader parts are timed for scale: the yearly step (`sim::yearly`) within
//! the year's end, and the land's use (`land::update_land_use` and
//! `land::delta_fields`) within the yearly step.
//!
//! Since the speed bar was read (December 2026) the two large parts are split
//! too, so that the timer is how a slow year is read. The year's end outside
//! `yearly` is timed system by system (`end: books`, `end: tasks`, and so on
//! to `end: record`, the yearly snapshot), and the months section by section
//! of the market's month (`econ::month_ledger`: `month: households` for what
//! the households and landlords want, `month: clearing` for the asks laid
//! against what each market holds, and so on), with what follows the market
//! in `sim::run_month` as `month: after` (the ways' works, the money's check,
//! the observer) and `month: by month` (`by_month::month` whole). The month's
//! review and entry by month are `review` and `entry`, inside `month: by
//! month`, as before.
//!
//! Since the region was doubled (speed-2x, 20 December 2026) the yearly step
//! is split system by system too (`yearly: people` to `yearly: harvest`), the
//! land's use into its bids, towns, mines and delivered prices (`land: bids`
//! to `land: delta`), and the courses of the year's roads into the search for
//! places and courses (`courses: find`) and, inside it, each link's box, search
//! and grading (`courses: box`, `courses: seek`, `courses: grade`).
//!
//! Since the late year was laid out by its parts (year-fast, 21 December
//! 2026) each step keeps the process's processor seconds beside the clock's
//! (all the process's threads together: the machine is shared, and the clock
//! swells with every other program on it), and the last year's parts are
//! handed to whoever asks (`last_year`), so that a program that plays a
//! history (`examples/year_parts.rs`) writes them as a table. The timer reads
//! nothing of the state and writes nothing to it: a timed game is the same game.
//!
use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::Instant;

/// The steps timed, in the order they are printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The year's twelve months (`sim::run_month`, each whole).
    Months,
    /// The year's end (`sim::end_year`, whole): the yearly step, the books,
    /// the gauges, the record.
    YearEnd,
    /// `sim::yearly`, inside the year's end: the rest of the year's end is
    /// the books, the gauges, the chronicle and the record.
    Yearly,
    /// `land::update_land_use` and `land::delta_fields`, inside `yearly`.
    LandUse,
    /// `firms::review`.
    Review,
    /// `firms::entry`.
    Entry,
    /// `firms::update_productivity`, which makes `same_counts` among other things.
    Productivity,
    /// `firms::same_method_counts` once on its own: one refresh of `same_counts`.
    SameCounts,
    /// `land::update_transport`, every call.
    Transport,
    /// `railways::plan`.
    RailPlan,
    /// Needs with an end (`wants::choose`), inside the months: the households'
    /// and the landlords' choice where an end acts.
    Wants,
    // The year's end outside `yearly`, system by system (`sim::end_year`)
    /// `accounts::close_year`: the books.
    EndBooks,
    /// `tasks::close_year`: the tasks' and machines' year.
    EndTasks,
    /// `machines::close_year`.
    EndMachines,
    /// `reckoning::close_year`.
    EndReckoning,
    /// `gauges::close_year`.
    EndGauges,
    /// `owners::close_year`.
    EndOwners,
    /// `pay::close_year`.
    EndPay,
    /// `ages::close_year`.
    EndAges,
    /// `purse::close_year`: the state's year.
    EndPurse,
    /// `who_works::close_year`.
    EndWhoWorks,
    /// `care::end_year`.
    EndCare,
    /// `courses::close_year`.
    EndCourses,
    /// `rail_course::close_year`.
    EndRailCourse,
    /// `squares::close_year`.
    EndSquares,
    /// `observer::yearly`.
    EndObserver,
    /// `chronicle::yearly`.
    EndChronicle,
    /// The yearly snapshot: `record::snapshot`, the harvest's and the mines'.
    EndRecord,
    // The market's month (`econ::month_ledger`), section by section
    /// What the households and the landlords want to buy.
    MonthHouseholds,
    /// The land's units: what each would pay for hands.
    MonthLand,
    /// The works' coefficients at their own place.
    MonthFirms,
    /// The labour market: one wage a town.
    MonthLabour,
    /// The asks of every buyer, line by line (the firms' buying among them).
    MonthAsks,
    /// What each market was asked, and the share it could give.
    MonthClearing,
    /// The works make what their scarcest input allows.
    MonthExecute,
    /// The money's flows.
    MonthMoney,
    /// The inventories: sales out, the make in.
    MonthStocks,
    /// Trade between towns.
    MonthTrade,
    /// Prices answer the stocks.
    MonthPrices,
    /// Dividends, the common fund, the issue.
    MonthDividends,
    /// The bookkeeping for the year and for the observers.
    MonthBookkeeping,
    /// What follows the market in `sim::run_month`: the long run's note, the
    /// ways' works, the money counted and checked, the observer.
    MonthAfter,
    /// `by_month::month` whole: the month's review and entry (also timed
    /// as `review` and `entry`) and the rings they read.
    MonthByMonth,
    /// The month's line (`line::month`), inside `month: households`.
    MonthLine,
    // The yearly step (`sim::yearly`), part by part, so that what is left of
    // `yearly` beside them is small
    /// `people::growth` and `people::migration`.
    YearlyPeople,
    /// `tech::discovery` and `tech::diffusion`.
    YearlyTech,
    /// `sim::update_roads`: the year's carting laid on the ways, and the roads it wears.
    YearlyRoads,
    /// `traffic::year`.
    YearlyTraffic,
    /// `crossings::yearly`.
    YearlyCrossings,
    /// `ports::yearly`.
    YearlyPorts,
    /// `highways::yearly`.
    YearlyHighways,
    /// `canals::year_traffic` and `canals::plan`.
    YearlyCanals,
    /// `peopling::found_towns` and `peopling::move_with_cells`.
    YearlyFounding,
    /// `sim::after_transport`, both calls.
    YearlyAfterTransport,
    /// `far::year`.
    YearlyFar,
    /// `harvest::yearly`.
    YearlyHarvest,
    // The land's use, inside `land use`
    /// `land::sector_bids`: every land sector's bid on every square.
    LandBids,
    /// `towns::update_urban`.
    LandUrban,
    /// `mines::review`.
    LandMines,
    /// `land::delta_fields`: each good's delivered price on every square.
    LandDelta,
    // The courses (`end: courses`), inside it
    /// `courses::find`: places for the year's new links, and a course for each.
    CoursesFind,
    /// Inside it: each link's box laid and priced (`courses::priced`).
    CoursesBox,
    /// Each link's search (`finder::seek`).
    CoursesSeek,
    /// Each built course graded (`finder::grade`, three a link).
    CoursesGrade,
    // The month's line (`line::find`), part by part
    /// Before the sweep: the works' runs, the asks, the hours at home.
    LineSetup,
    /// The sweep (`line::sweep`): the households' choice, every good's ways
    /// costed and its line found over every town (`line::solve`).
    LineSolve,
    /// After the sweep: what the line asks of every way, the works to be built.
    LineEnd,
    /// The heap's entries taken in `line::solve`, counted (no seconds).
    LinePops,
    // The works' entry (`firms::entry_where`), part by part
    /// The towns' proposals (`entry::proposals`).
    EntryPropose,
    /// The proposals taken in turn, each trade weighed again as works go on the line.
    EntryQueue,
    /// `firms::evaluate_sites`, every call.
    EntrySites,
    /// A plan read on the line (`Line::left`), every call.
    EntryLeft,
    /// The load a plan is built to (`Line::size`), every call.
    EntrySize,
    /// `works::Pools::new`.
    EntryPools,
}

const N: usize = 74;
const NAMES: [&str; N] = [
    "months",
    "year's end",
    "yearly",
    "land use",
    "review",
    "entry",
    "update_productivity",
    "same_counts",
    "update_transport",
    "railways::plan",
    "wants",
    "end: books",
    "end: tasks",
    "end: machines",
    "end: reckoning",
    "end: gauges",
    "end: owners",
    "end: pay",
    "end: ages",
    "end: purse",
    "end: who works",
    "end: care",
    "end: courses",
    "end: rail course",
    "end: squares",
    "end: observer",
    "end: chronicle",
    "end: record",
    "month: households",
    "month: land",
    "month: firms",
    "month: labour",
    "month: asks",
    "month: clearing",
    "month: execute",
    "month: money",
    "month: stocks",
    "month: trade",
    "month: prices",
    "month: dividends",
    "month: bookkeeping",
    "month: after",
    "month: by month",
    "month: line",
    "yearly: people",
    "yearly: tech",
    "yearly: roads",
    "yearly: traffic",
    "yearly: crossings",
    "yearly: ports",
    "yearly: highways",
    "yearly: canals",
    "yearly: founding",
    "yearly: after transport",
    "yearly: far",
    "yearly: harvest",
    "land: bids",
    "land: urban",
    "land: mines",
    "land: delta",
    "courses: find",
    "courses: box",
    "courses: seek",
    "courses: grade",
    "line: setup",
    "line: solve",
    "line: end",
    "line: pops",
    "entry: propose",
    "entry: queue",
    "entry: sites",
    "entry: left",
    "entry: size",
    "entry: pools",
];

/// Whether the turn is timed (read once from `ISOSTATE_TURN_TIMES`).
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISOSTATE_TURN_TIMES").is_ok_and(|v| !v.is_empty() && v != "0"))
}

#[derive(Clone, Copy)]
struct Sums {
    secs: [f64; N],
    /// The process's processor seconds, all its threads together.
    cpu: [f64; N],
    calls: [u32; N],
    years: u32,
}

impl Default for Sums {
    fn default() -> Self {
        Sums { secs: [0.0; N], cpu: [0.0; N], calls: [0; N], years: 0 }
    }
}

thread_local! {
    // each run is played on one thread (a sweep's runs on several), so each
    // thread keeps its own year and run
    static YEAR: RefCell<Sums> = RefCell::new(Sums::default());
    static RUN: RefCell<Sums> = RefCell::new(Sums::default());
    static LAST: RefCell<Sums> = RefCell::new(Sums::default());
}

/// The processor seconds this process has used so far, all its threads
/// together (Windows' `GetProcessTimes`, elsewhere the process's own clock),
/// or nothing where the platform does not say.
#[cfg(windows)]
pub fn process_cpu_seconds() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime(u32, u32);
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn GetProcessTimes(h: *mut std::ffi::c_void, a: *mut FileTime, b: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    }
    let (mut a, mut b, mut k, mut u) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
    // SAFETY: the process's own pseudo-handle, and four times that are ours for the call
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) };
    let s = |f: &FileTime| ((u64::from(f.1) << 32) | u64::from(f.0)) as f64 * 1e-7;
    if ok == 0 { 0.0 } else { s(&k) + s(&u) }
}

#[cfg(all(unix, not(windows)))]
pub fn process_cpu_seconds() -> f64 {
    #[repr(C)]
    struct TimeSpec {
        sec: i64,
        nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: i32, t: *mut TimeSpec) -> i32;
    }
    // CLOCK_PROCESS_CPUTIME_ID: 2 on Linux, 12 on the Mac
    const CLOCK: i32 = if cfg!(target_os = "macos") { 12 } else { 2 };
    let mut t = TimeSpec { sec: 0, nsec: 0 };
    // SAFETY: a struct of the platform's layout on 64-bit systems, ours for the call
    let ok = unsafe { clock_gettime(CLOCK, &mut t) };
    if ok != 0 { 0.0 } else { t.sec as f64 + t.nsec as f64 * 1e-9 }
}

#[cfg(not(any(windows, unix)))]
pub fn process_cpu_seconds() -> f64 {
    0.0
}

/// The clock and the processor, read together.
#[derive(Clone, Copy)]
struct Mark {
    t: Instant,
    cpu: f64,
}

impl Mark {
    fn now() -> Mark {
        Mark { t: Instant::now(), cpu: process_cpu_seconds() }
    }
}

fn add(step: Step, from: Mark, to: Mark) {
    YEAR.with(|y| {
        let mut y = y.borrow_mut();
        y.secs[step as usize] += (to.t - from.t).as_secs_f64();
        y.cpu[step as usize] += to.cpu - from.cpu;
        y.calls[step as usize] += 1;
    });
}

/// `secs` of `calls` calls added to `step`: time taken on another thread
/// (the core's own, `threads::pool`) and added on the year's, whose timer
/// keeps the year. The seconds of steps worked on several threads at once
/// add up to more than the clock's (`courses: seek` and its like beside
/// `courses: find`).
pub fn add_calls(step: Step, secs: f64, calls: u32) {
    if calls == 0 || !on() {
        return;
    }
    YEAR.with(|y| {
        let mut y = y.borrow_mut();
        y.secs[step as usize] += secs;
        // (measured on the pool's own threads by their clock: the processor's
        // seconds of the whole step are in the step that holds them)
        y.cpu[step as usize] += secs;
        y.calls[step as usize] += calls;
    });
}

/// `f`, timed as `step` when the turn is timed.
pub fn time<R>(step: Step, f: impl FnOnce() -> R) -> R {
    if !on() {
        return f();
    }
    let t0 = Mark::now();
    let r = f();
    add(step, t0, Mark::now());
    r
}

/// A guard that times `step` from now until it is dropped (None when the
/// turn is not timed).
pub fn timer(step: Step) -> Option<Guard> {
    on().then(|| Guard { step, t0: Mark::now() })
}

pub struct Guard {
    step: Step,
    t0: Mark,
}

impl Drop for Guard {
    fn drop(&mut self) {
        add(self.step, self.t0, Mark::now());
    }
}

/// A stopwatch of laps, for a long function timed section by section: each
/// `lap` adds the time since the last (or since `laps()`) to its step. None
/// when the turn is not timed, so that `lap` costs one test.
pub fn laps() -> Option<Laps> {
    on().then(|| Laps { t0: Mark::now() })
}

pub struct Laps {
    t0: Mark,
}

impl Laps {
    /// The time since the last lap, added to `step`.
    pub fn lap(&mut self, step: Step) {
        let now = Mark::now();
        add(step, self.t0, now);
        self.t0 = now;
    }
}

/// `lap` on an `Option<Laps>`, a no-op when the turn is not timed.
pub fn lap(laps: &mut Option<Laps>, step: Step) {
    if let Some(l) = laps {
        l.lap(step);
    }
}

/// What was timed before the first recorded month (the island made, the
/// warm-up) is forgotten.
pub fn start_run() {
    if on() {
        YEAR.with(|y| *y.borrow_mut() = Sums::default());
        RUN.with(|r| *r.borrow_mut() = Sums::default());
    }
}

fn line(head: &str, s: &Sums) -> String {
    let total = s.secs[Step::Months as usize] + s.secs[Step::YearEnd as usize];
    let cpu = s.cpu[Step::Months as usize] + s.cpu[Step::YearEnd as usize];
    let mut out = format!("{head}: {total:.3} s = months {:.3} + year's end {:.3} (processor {cpu:.3} s);", s.secs[0], s.secs[1]);
    for k in 2..N {
        let share = if total > 0.0 { 100.0 * s.secs[k] / total } else { 0.0 };
        out.push_str(&format!(" {} {:.4} ({share:.1}%, {} calls)", NAMES[k], s.secs[k], s.calls[k]));
    }
    out
}

/// The year's end: its line to stderr, and the year added to the run's.
pub fn year_done(year: i64) {
    if !on() {
        return;
    }
    let y = YEAR.with(|y| std::mem::take(&mut *y.borrow_mut()));
    if std::env::var("ISOSTATE_TURN_TIMES").is_ok_and(|v| v != "quiet") {
        eprintln!("{}", line(&format!("turn {year}"), &y));
    }
    LAST.with(|l| *l.borrow_mut() = y);
    RUN.with(|r| {
        let mut r = r.borrow_mut();
        for k in 0..N {
            r.secs[k] += y.secs[k];
            r.cpu[k] += y.cpu[k];
            r.calls[k] += y.calls[k];
        }
        r.years += 1;
    });
}

/// A step's time in a year: its name as the line prints it, the clock's
/// seconds, the processor's (all the process's threads), and its calls.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: &'static str,
    pub secs: f64,
    pub cpu: f64,
    pub calls: u32,
}

/// The last year this thread closed, step by step in the order printed
/// (empty when the turn is not timed). The steps nest (`months` holds the
/// `month:` steps, `year's end` holds `yearly`, which holds `land use`), as
/// the module's head says.
pub fn last_year() -> Vec<Part> {
    if !on() {
        return Vec::new();
    }
    LAST.with(|l| {
        let l = l.borrow();
        (0..N).map(|k| Part { name: NAMES[k], secs: l.secs[k], cpu: l.cpu[k], calls: l.calls[k] }).collect()
    })
}

/// The run's end: its totals to stderr.
pub fn run_done() {
    if !on() {
        return;
    }
    let r = RUN.with(|r| std::mem::take(&mut *r.borrow_mut()));
    if r.years > 0 {
        eprintln!("{}", line(&format!("turn, the run's {} years", r.years), &r));
    }
}
