//! The stopwatch as `iso-run run --stopwatch` prints it: for each year every step of a day,
//! the costliest first, each part of a step under it. The steps themselves are named where
//! they are taken, with `base::watch!`.

use crate::memory;
use crate::pace::now;
use base::keep::to_bytes;
use base::Day;
use base::watch::{self, Clock, Taken};
use board::ProjectState;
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
struct Sum { nanos: u64, longest: u64, times: u64, asked: u64 }

impl Sum {
    /// What was taken on one more day, or in one more year: the longest times of the days are added up like the days themselves.
    fn and(&mut self, t: &Taken) {
        self.nanos += t.nanos;
        self.longest += t.longest;
        self.times += t.times;
        self.asked += t.asked;
    }
    fn taken(&self, name: &'static str) -> Taken { Taken { name, nanos: self.nanos, longest: self.longest, times: self.times, asked: self.asked } }
}

/// How the projects stand, and what a kept year weighs: whatever is copied costs by its bytes.
pub(crate) fn weighs(world: &World) {
    let (board, ways, books) = (world.board(), world.ways(), world.books());
    let plans = |state: ProjectState| board.projects_alive().filter(|p| p.1.state == state).count();
    println!("\n  of the projects {} wait, {} rise and {} stand still", plans(ProjectState::Waiting), plans(ProjectState::Rising), plans(ProjectState::Stopped));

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
pub(crate) struct Sheet { all: BTreeMap<&'static str, Sum>, years: u64, year: BTreeMap<&'static str, Sum>, days: Vec<OneDay> }

/// What every step took on one day, in billionths of a second.
struct OneDay { day: Day, whole: u64, steps: Vec<(&'static str, u64)> }

/// So many of the slowest days are told of.
const SLOWEST: usize = 10;

impl Sheet {
    /// Takes down a day. A mean says nothing of the one day in a hundred on which everything waits for a single thing, and that is the day that is noticed.
    pub fn day(&mut self, day: Day) {
        let taken = watch::take();
        for t in &taken { self.year.entry(t.name).or_default().and(t); }
        let whole = taken.iter().filter(|t| !t.name.contains('/')).map(|t| t.nanos).sum();
        self.days.push(OneDay { day, whole, steps: taken.iter().map(|t| (t.name, t.nanos)).collect() });
    }

    /// The slowest days, and what took longer on each of them than on others.
    fn slowest(&self) {
        let n = self.days.len();
        if n < SLOWEST { return; }
        let mut by: Vec<&OneDay> = self.days.iter().collect();
        by.sort_by_key(|d| (std::cmp::Reverse(d.whole), d.day));
        let seconds = |nanos: u64| nanos as f64 / 1e9;
        let mut usual: BTreeMap<&str, u64> = BTreeMap::new();
        for d in &self.days { for (step, nanos) in &d.steps { *usual.entry(step).or_default() += nanos; } }
        let over = |step: &str, nanos: u64| nanos as f64 - usual.get(step).map_or(0.0, |all| (*all as f64 - nanos as f64).max(0.0)) / (n - 1) as f64;
        println!("\n  the slowest of {n} days; the middle one took {:.3} s, one in a hundred {:.3} s or more", seconds(by[n / 2].whole), seconds(by[n / 100].whole));
        for d in by.iter().take(SLOWEST) {
            let mut more: Vec<(f64, &str)> = d.steps.iter().map(|(step, nanos)| (over(step, *nanos), *step)).filter(|m| m.0 > 0.1 * d.whole as f64).collect();
            // Of a step and a part of it that took nearly all of that, the part says more.
            let all = more.clone();
            more.retain(|(much, step)| !all.iter().any(|(part, other)| other.strip_prefix(step).is_some_and(|o| o.starts_with('/')) && *part > 0.7 * much));
            more.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
            let more: Vec<String> = more.iter().take(4).map(|(much, step)| format!("{step} {:+.3}", much / 1e9)).collect();
            let at = d.day.date();
            println!("  {}-{:02}-{:02} {:>8.3} s   {}", at.year, at.month.0 + 1, at.day, seconds(d.whole), more.join(", "));
        }
    }

    /// Takes down a year, and prints it if it is wanted.
    pub fn year(&mut self, year: i32, print: bool) {
        // What was done since its last day belongs to it too.
        let mut sums = std::mem::take(&mut self.year);
        for t in watch::take() { sums.entry(t.name).or_default().and(&t); }
        let taken: Vec<Taken> = sums.iter().map(|(name, s)| s.taken(name)).collect();
        for t in &taken { self.all.entry(t.name).or_default().and(t); }
        self.years += 1;
        if print { println!("{}", table(&format!("{year}"), &taken, 1)); }
    }

    /// Seconds that a step took in all the years. None where nobody took it.
    pub fn of(&self, step: &str) -> Option<f64> { self.all.get(step).map(|s| s.nanos as f64 / 1e9) }

    /// The mean of all years, when there were several.
    pub fn end(&self) {
        if self.years > 1 {
            let all: Vec<Taken> = self.all.iter().map(|(name, s)| s.taken(name)).collect();
            println!("{}", table(&format!("the mean of {} years", self.years), &all, self.years));
        }
        self.slowest();
        if let Some((now, most)) = memory::held() {
            println!("memory: {:.0} MB now, {:.0} MB at the most", now as f64 / 1e6, most as f64 / 1e6);
        }
    }
}

/// Do the years of a long life grow slower than its people grow in number? What a year takes for a head is held against what it took in the third to the seventh year of the run: before that a
/// country is young, and nothing has piled up in it. Where it goes on growing something is kept that nobody needs any more, or somebody looks at everybody else.
#[derive(Default)]
pub(crate) struct Slower { heads: Vec<f64>, told: f64 }

impl Slower {
    const YOUNG: usize = 2;
    const FIRST: usize = 7;

    /// How many times as much a head takes now as it did then. None as long as there is nothing to hold it against.
    pub fn year(&mut self, seconds: f64, people: u64) -> Option<f64> {
        self.heads.push(seconds / people.max(1) as f64);
        if self.heads.len() < Self::FIRST + 3 { return None; }
        // One slow year may be somebody else at work on the computer.
        let middle = |part: &[f64]| { let mut all = part.to_vec(); all.sort_by(f64::total_cmp); all[all.len() / 2] };
        Some(middle(&self.heads[self.heads.len() - 3..]) / middle(&self.heads[Self::YOUNG..Self::FIRST]).max(1e-12))
    }

    /// Says so when it has become half as much again since it was last said.
    pub fn tell(&mut self, year: i32, times: f64) {
        if times < self.told.max(1.0) + 0.5 { return; }
        self.told = times;
        eprintln!("SLOWER: the years up to {year} take {times:.1} times as long for each head as those at the beginning did. Put the country away (--keep-at) and look at it with --take-up FILE --stopwatch");
    }
}

fn table(what: &str, taken: &[Taken], years: u64) -> String {
    let whole: u64 = taken.iter().filter(|t| !t.name.contains('/')).map(|t| t.nanos).sum();
    let mut out = format!("\n  {what}\n  {:>9} {:>9} {:>6} {:>11} {:>10} {:>12}  step\n", "seconds", "longest", "share", "times", "each, us", "asked memory");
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
            "  {:>9.3} {:>9.3} {:>5.1}% {:>11} {:>10.1} {:>12}  {}{}\n",
            t.nanos as f64 / 1e9 / years,
            t.longest as f64 / 1e9 / years,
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
