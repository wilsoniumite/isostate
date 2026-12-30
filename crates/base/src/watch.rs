//! A stopwatch for the steps of a day: how long each took, how often it was taken, and how
//! often it asked for memory.
//!
//! The world may not look at a clock, so whoever may hands one in ([`start`]). Until somebody
//! does, a step costs one look at a flag. Nothing that is decided can hang on it: what was
//! measured can only be read by whoever takes it down ([`take`]), and that is `iso-run`.
//!
//! ```ignore
//! let _step = base::watch!("morning/dues");
//! ```
//!
//! The step ends where the name goes out of sight. A name with a stroke in it is a part of
//! what stands before the stroke, and the table is printed as that tree. What is measured is
//! the clock's time on the thread that takes the step. A step that several threads take at
//! once adds up what each of them needed, and can so come to more than the step round it. A
//! thread that waits for others may meanwhile do some of their work, which then counts twice.
//! On one thread none of this arises.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

/// What a stopwatch goes by.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Billionths of a second since any moment.
    pub now: fn() -> u64,
    /// How often this thread has asked for memory since any moment.
    pub asked: fn() -> u64,
}

static CLOCK: OnceLock<Clock> = OnceLock::new();
static RUNS: AtomicBool = AtomicBool::new(false);
static APART: AtomicBool = AtomicBool::new(false);
static STEPS: Mutex<Vec<&'static Step>> = Mutex::new(Vec::new());
static FILMS: AtomicBool = AtomicBool::new(false);
static FILM: Mutex<Vec<Shot>> = Mutex::new(Vec::new());
static THREADS: AtomicU64 = AtomicU64::new(0);
thread_local! { static THREAD: u64 = THREADS.fetch_add(1, Relaxed); }

/// One time that a step was taken: by which thread, from when to when.
#[derive(Clone, Copy, Debug)]
pub struct Shot { pub thread: u64, pub name: &'static str, pub from: u64, pub to: u64 }

/// From now on every single step is written down with its thread and its times: for a day or two, to see who waits for whom.
pub fn film(on: bool) { FILMS.store(on, Relaxed); }
/// What was filmed since this was last asked.
pub fn shots() -> Vec<Shot> { std::mem::take(&mut *FILM.lock().unwrap_or_else(PoisonError::into_inner)) }

/// One step, wherever it stands in the code. Made by [`crate::watch!`].
#[derive(Debug)]
pub struct Step {
    pub name: &'static str,
    nanos: AtomicU64,
    longest: AtomicU64,
    times: AtomicU64,
    asked: AtomicU64,
    listed: AtomicBool,
}

/// What came of a step since it was last taken down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub name: &'static str,
    pub nanos: u64,
    /// The one time that it took longest. Where many are taken side by side everybody waits for that one.
    pub longest: u64,
    pub times: u64,
    pub asked: u64,
}

/// A step that is being taken. It ends when this is let go of.
#[must_use = "the step ends at once"]
pub struct Running(Option<Begun>);
struct Begun { step: &'static Step, clock: Clock, nanos: u64, asked: u64 }

/// From now on every step is measured.
pub fn start(clock: Clock) { RUNS.store(CLOCK.set(clock).is_ok() || CLOCK.get().is_some(), Relaxed); }
pub fn stop() { RUNS.store(false, Relaxed); }
pub fn runs() -> bool { RUNS.load(Relaxed) }
/// Whoever is measured one after another, each with all threads for himself, and not all at once:
/// what a part then takes by the clock says how well it shares out its work. Nothing comes out
/// otherwise for it.
pub fn set_apart(apart: bool) { APART.store(apart, Relaxed); }
pub fn apart() -> bool { APART.load(Relaxed) }

/// What was measured since this was last asked, by name. The next count begins at nought.
pub fn take() -> Vec<Taken> {
    let steps = STEPS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut out: Vec<Taken> = Vec::with_capacity(steps.len());
    for s in steps.iter() {
        let t = Taken { name: s.name, nanos: s.nanos.swap(0, Relaxed), longest: s.longest.swap(0, Relaxed), times: s.times.swap(0, Relaxed), asked: s.asked.swap(0, Relaxed) };
        // The same name may stand in several places.
        match out.iter_mut().find(|o| o.name == t.name) {
            Some(o) => {
                o.nanos += t.nanos;
                o.longest = o.longest.max(t.longest);
                o.times += t.times;
                o.asked += t.asked;
            }
            None => out.push(t),
        }
    }
    out.retain(|t| t.times > 0);
    out.sort_by_key(|t| t.name);
    out
}

impl Step {
    pub const fn new(name: &'static str) -> Step {
        Step { name, nanos: AtomicU64::new(0), longest: AtomicU64::new(0), times: AtomicU64::new(0), asked: AtomicU64::new(0), listed: AtomicBool::new(false) }
    }

    #[inline]
    pub fn begin(&'static self) -> Running {
        if !RUNS.load(Relaxed) {
            return Running(None);
        }
        self.begun()
    }

    #[cold]
    fn begun(&'static self) -> Running {
        if !self.listed.swap(true, Relaxed) {
            STEPS.lock().unwrap_or_else(PoisonError::into_inner).push(self);
        }
        Running(CLOCK.get().map(|clock| Begun { step: self, clock: *clock, asked: (clock.asked)(), nanos: (clock.now)() }))
    }
}

impl Drop for Running {
    #[inline]
    fn drop(&mut self) {
        if let Some(b) = &self.0 {
            b.end();
        }
    }
}

impl Begun {
    #[cold]
    fn end(&self) {
        let now = (self.clock.now)();
        let nanos = now.saturating_sub(self.nanos);
        if FILMS.load(Relaxed) { FILM.lock().unwrap_or_else(PoisonError::into_inner).push(Shot { thread: THREAD.with(|t| *t), name: self.step.name, from: self.nanos, to: now }); }
        self.step.nanos.fetch_add(nanos, Relaxed);
        self.step.longest.fetch_max(nanos, Relaxed);
        self.step.asked.fetch_add((self.clock.asked)().saturating_sub(self.asked), Relaxed);
        self.step.times.fetch_add(1, Relaxed);
    }
}

/// Measures from here to the end of the block, if anybody has handed in a clock.
#[macro_export]
macro_rules! watch {
    ($name:expr) => {{
        static STEP: $crate::watch::Step = $crate::watch::Step::new($name);
        STEP.begin()
    }};
}

/// Does one thing as a step of its own, and gives back what came of it: `timed!("act/works/rivers", self.share_rivers(look));`.
#[macro_export]
macro_rules! timed {
    ($name:expr, $what:expr) => {{
        let _step = $crate::watch!($name);
        $what
    }};
}
