//! The stopwatch as `iso-run run --stopwatch` prints it: for each year every step of a day,
//! the costliest first, each part of a step under it. The steps themselves are named where
//! they are taken, with `base::watch!`.

use crate::memory;
use crate::pace::now;
use base::keep::to_bytes;
use base::watch::{self, Clock, Taken};
use board::{ProjectState, WorksState};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Instant;
use world::World;

/// Parts of a step that took less than this share of the year are left out.
const LEAST: f64 = 0.002;

/// Billionths of a second since it was first asked.
fn nanos() -> u64 {
    static SINCE: OnceLock<Instant> = OnceLock::new();
    let since = *SINCE.get_or_init(now);
    now().duration_since(since).as_nanos() as u64
}

/// By the clock, or by what each thread really did (`work`): others at work on the computer make
/// every step longer by the clock and hardly change its work.
pub(crate) fn start(work: bool) {
    let by_work = work && worked().is_some();
    if work && !by_work { eprintln!("this system does not say what a thread has done: the stopwatch goes by the clock"); }
    watch::start(Clock { now: if by_work { || worked().unwrap_or(0) } else { nanos }, asked: memory::asked });
}

/// Billionths of a second that this thread has been at work.
#[cfg(target_os = "windows")]
fn worked() -> Option<u64> {
    use core::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn QueryThreadCycleTime(thread: *mut c_void, cycles: *mut u64) -> i32;
    }
    let cycles = || {
        let mut c = 0u64;
        // SAFETY: the handle stands for the thread that asks, and the number is ours.
        let told = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
        (told != 0).then_some(c)
    };
    /// Beats of the processor in a billionth of a second. Whoever counts them may be sent to sleep
    /// meanwhile, so the best of many short tries holds.
    static PACE: OnceLock<f64> = OnceLock::new();
    let pace = *PACE.get_or_init(|| {
        let one = || {
            let (from, at) = (cycles().unwrap_or(0), now());
            while now().duration_since(at).as_micros() < 500 {}
            (cycles().unwrap_or(0) - from) as f64 / now().duration_since(at).as_nanos() as f64
        };
        (0..40).map(|_| one()).fold(0.0, f64::max)
    });
    cycles().filter(|_| pace > 0.0).map(|c| (c as f64 / pace) as u64)
}

#[cfg(target_os = "linux")]
fn worked() -> Option<u64> {
    // Its first figure is the time on a processor, in billionths of a second.
    std::fs::read_to_string("/proc/thread-self/schedstat").ok()?.split(' ').next()?.parse().ok()
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn worked() -> Option<u64> { None }

/// Prints what was measured while the region was made ready.
pub(crate) fn beginning() { println!("{}", table("the beginning", &watch::take(), 1)); }

#[derive(Clone, Copy, Default)]
struct Sum { nanos: u64, times: u64, asked: u64 }

/// How many of everything there are, what is over among them, and what a kept year weighs.
/// Whatever is gone through every day costs by its rows, and whatever is copied by its bytes.
pub(crate) fn lists(world: &World) {
    let (board, land, ways, books) = (world.board(), world.land(), world.ways(), world.books());
    let [purses, stores, deals] = books.rows();
    let rows: [(&str, usize, usize); 13] = [
        ("towns", board.towns.len(), board.towns_alive().count()),
        ("groups", board.groups.len(), board.groups.rows().iter().filter(|g| g.gone.is_none()).count()),
        ("works", board.works.len(), board.works.rows().iter().filter(|w| !matches!(w.state, WorksState::Derelict | WorksState::Gone)).count()),
        ("firms", board.firms.len(), board.firms.rows().iter().filter(|f| f.gone.is_none()).count()),
        ("projects", board.projects.len(), board.projects.rows().iter().filter(|p| matches!(p.state, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped)).count()),
        ("purses", purses, books.purses().count()),
        ("stores", stores, books.stores().count()),
        ("promises", deals, books.deals().count()),
        ("tracts", land.tracts.len(), land.tracts.rows().iter().filter(|t| t.into.is_empty()).count()),
        ("sites", land.sites.len(), land.sites.rows().iter().filter(|s| s.gone.is_none()).count()),
        ("streets", land.streets.len(), land.streets.rows().iter().filter(|s| s.gone.is_none()).count()),
        ("links", ways.links.len(), ways.links.rows().iter().filter(|l| l.closed.is_none()).count()),
        ("nodes", ways.nodes.len(), ways.nodes.rows().iter().filter(|n| n.gone.is_none()).count()),
    ];
    println!("\n  what the lists hold\n  {:<10} {:>9} {:>9}", "", "rows", "standing");
    for (name, all, standing) in rows { println!("  {name:<10} {all:>9} {standing:>9}"); }
    let plans = |state: ProjectState| board.projects_alive().filter(|p| p.1.state == state).count();
    println!("  of the projects {} wait, {} rise and {} stand still", plans(ProjectState::Waiting), plans(ProjectState::Rising), plans(ProjectState::Stopped));

    let weighs = |bytes: Vec<u8>| bytes.len() as f64 / 1e6;
    let parts: [(&str, f64); 6] = [
        ("all of it", weighs(world.keep_year())),
        ("routes on the board", weighs(to_bytes(&board.routes))),
        ("wares on the board", weighs(to_bytes(&board.wares))),
        ("the rest of the board", weighs(to_bytes(board))),
        ("the ways", weighs(to_bytes(ways))),
        ("the books", weighs(to_bytes(books))),
    ];
    println!("\n  what a kept year weighs, in MB");
    for (name, mb) in parts {
        let mb = if name == "the rest of the board" { mb - parts[1].1 - parts[2].1 } else { mb };
        println!("  {name:<22} {mb:>8.1}");
    }
    let (mut routes, mut links) = (0usize, 0usize);
    for r in board.routes.rows() {
        for route in r.loads.rows().iter().chain(r.people.rows()).flatten() {
            routes += 1;
            links += route.links.len();
        }
    }
    println!("  {routes} routes from town to town with {links} links on them");
}

/// Everything measured in a run.
#[derive(Default)]
pub(crate) struct Sheet { all: BTreeMap<&'static str, Sum>, years: u64 }

impl Sheet {
    /// Takes down a year, and prints it if it is wanted.
    pub fn year(&mut self, year: i32, print: bool) {
        let taken = watch::take();
        for t in &taken {
            let s = self.all.entry(t.name).or_default();
            s.nanos += t.nanos;
            s.times += t.times;
            s.asked += t.asked;
        }
        self.years += 1;
        if print { println!("{}", table(&format!("{year}"), &taken, 1)); }
    }

    /// The mean of all years, when there were several.
    pub fn end(&self) {
        if self.years > 1 {
            let all: Vec<Taken> = self.all.iter().map(|(name, s)| Taken { name, nanos: s.nanos, times: s.times, asked: s.asked }).collect();
            println!("{}", table(&format!("the mean of {} years", self.years), &all, self.years));
        }
        if let Some((now, most)) = memory::held() {
            println!("memory: {:.0} MB now, {:.0} MB at the most", now as f64 / 1e6, most as f64 / 1e6);
        }
    }
}

fn table(what: &str, taken: &[Taken], years: u64) -> String {
    let whole: u64 = taken.iter().filter(|t| !t.name.contains('/')).map(|t| t.nanos).sum();
    let mut out = format!("\n  {what}\n  {:>9} {:>6} {:>11} {:>10} {:>12}  step\n", "seconds", "share", "times", "each, us", "asked memory");
    under(None, 0, taken, whole.max(1) as f64, years.max(1) as f64, &mut out);
    out
}

/// The parts of one step, and below each its own.
fn under(of: Option<&str>, deep: usize, all: &[Taken], whole: f64, years: f64, out: &mut String) {
    let mut here: Vec<&Taken> = all
        .iter()
        .filter(|t| match of {
            None => !t.name.contains('/'),
            Some(of) => t.name.strip_prefix(of).and_then(|n| n.strip_prefix('/')).is_some_and(|n| !n.contains('/')),
        })
        .collect();
    here.sort_by_key(|t| (std::cmp::Reverse(t.nanos), t.name));
    for t in here {
        if deep > 0 && (t.nanos as f64) < whole * LEAST { continue; }
        out.push_str(&format!(
            "  {:>9.3} {:>5.1}% {:>11} {:>10.1} {:>12}  {}{}\n",
            t.nanos as f64 / 1e9 / years,
            100.0 * t.nanos as f64 / whole,
            (t.times as f64 / years).round(),
            t.nanos as f64 / 1e3 / t.times.max(1) as f64,
            (t.asked as f64 / years).round(),
            "  ".repeat(deep),
            t.name.rsplit('/').next().unwrap_or(t.name),
        ));
        under(Some(t.name), deep + 1, all, whole, years, out);
    }
}
