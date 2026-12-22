//! The core's own threads: a pool of rayon's, kept apart from rayon's global
//! pool, on which a year's searches that read nothing of each other's results
//! are worked out at once: the roads' courses (`courses::find`), each good's
//! delivered prices (`land::delta_fields`), the paths from every town
//! (`transport::town_paths_by`) and the harbour trusts' berths (`ports::yearly`).
//!
//! Every piece of work given to them is worked out on its own, from the state
//! as it stands, and its result is laid on the state by the year's own thread
//! in one fixed order, or written to its own row, so the game is the same to
//! the bit on any number of threads, one among them. The pool is the core's
//! own, not rayon's global one, so that the viewer's frames, which use the
//! global pool, never wait behind a search, nor a search behind them.
//!
//! One thread fewer than the machine has, the last left to the view and the
//! year's own thread, or `ISOSTATE_THREADS` of them where that is set (1 works
//! every search on one thread, one after another).
//!
//! They stand where the year's own thread stands: at the normal priority in a
//! program with no window (the command's histories, the tests, the gate),
//! and a step below it once a thread of the program has been put behind a
//! window's frame (`behind`), as the game's window puts the year's
//! (tests/behind.rs holds both).
//!
//! A test plays a history on a pool of the size it asks for (`with`), or with
//! the roads' courses sought one after another as they were before the
//! threads (`in_turn`), and holds that every year comes out the same to the
//! byte (tests/threads.rs). There, and in every debug build, each link's
//! search is held to the rule that makes it so as it goes (`checked`,
//! `courses::find`).

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// How a test asked this thread's searches to be worked out (`with`, `in_turn`).
#[derive(Clone, Copy)]
struct Asked {
    pool: &'static rayon::ThreadPool,
    in_turn: bool,
}

thread_local! {
    static ASKED: Cell<Option<Asked>> = const { Cell::new(None) };
}

/// The pool: the one a test asked for on this thread (`with`), or the core's
/// own, made the first time it is asked for.
pub fn pool() -> &'static rayon::ThreadPool {
    if let Some(a) = ASKED.with(Cell::get) {
        return a.pool;
    }
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    let pool = POOL.get_or_init(|| {
        let machine = std::thread::available_parallelism().map_or(4, |n| n.get());
        let n = std::env::var("ISOSTATE_THREADS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n > 0).unwrap_or(machine.saturating_sub(1).max(1));
        made(n)
    });
    // the pool follows the year's own thread behind the window's, once (`behind`)
    if WINDOW.load(Ordering::Relaxed) && !POOL_BEHIND.swap(true, Ordering::Relaxed) {
        pool.broadcast(|_| step_back());
    }
    pool
}

/// Whether a thread of this program has been put behind a window's frame
/// (`behind`): the core's threads then stand behind it too.
static WINDOW: AtomicBool = AtomicBool::new(false);

/// Whether the core's own pool, made before any thread was put behind, has
/// been put behind since (`pool`).
static POOL_BEHIND: AtomicBool = AtomicBool::new(false);

/// A pool of `n` of the core's threads, standing where the year's own thread
/// stands: behind the window's where the program has one (`behind`).
fn made(n: usize) -> rayon::ThreadPool {
    let stand = |_| {
        if WINDOW.load(Ordering::Relaxed) {
            step_back();
        }
    };
    rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("isostate-core {i}")).start_handler(stand).build().expect("the core's threads")
}

/// The processor threads this program may run on: the machine's, or fewer where the program is
/// held to some of them (on Windows its affinity, which `start /affinity` and the Task Manager
/// set, and which the standard library's count leaves out). The pools are sized from it, so a
/// program held to four processors makes the threads a machine of four would, not a machine of
/// forty-eight's crowded onto four (docs/DEVLOG.md, 21 December 2026).
pub fn processors() -> usize {
    let machine = std::thread::available_parallelism().map_or(4, |n| n.get());
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn GetProcessAffinityMask(process: *mut std::ffi::c_void, mine: *mut usize, system: *mut usize) -> i32;
        }
        let (mut mine, mut system) = (0usize, 0usize);
        // SAFETY: the process's own pseudo-handle, and two words for the call to write
        let ok = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut mine, &mut system) };
        // (a mask of nought, or a machine of more than one group of processors, where the mask
        // is of one group only: the machine's count stands)
        let allowed = mine.count_ones() as usize;
        if ok != 0 && allowed > 0 && mine != system {
            return allowed.min(machine);
        }
    }
    machine
}

/// Put the thread this is called on behind the window's: a step below the
/// normal priority, so that where the processor's threads are all asked for at
/// once, the window's frame (its main thread, its render thread and the
/// engine's own pool, all at the normal priority) runs first, and the work
/// behind it (the year and its searches) takes what the frame leaves. The
/// viewer's scenery, built off the frame, stands between: at the normal
/// priority on all but two of the machine's threads (its `scenery_ahead`). On a machine with threads to spare it changes
/// nothing: a thread that is ready runs at once at any priority. Nor does it
/// change the game: only when a thread runs, never what it works out.
///
/// The core's threads follow: from the first thread put behind here, the
/// pool stands behind too (`pool`, `made`). In a program with no window
/// nothing calls this, and the pool stays at the normal priority beside the
/// year's own thread, which waits for it. Until 21 December 2026 the pool
/// stood behind in every program, and on a machine whose processors were all
/// asked for, a history played with no window waited on threads that every
/// other program's work came before: planet 7's year 1951 took 13.5 s of
/// processor and 169 s by the clock, against 13.7 s by the clock with every
/// thread at the normal priority (43 of 48 processors busy; docs/DEVLOG.md,
/// 21 December 2026).
///
/// The year's own thread and the core's threads were the window's equals
/// until 21 December 2026, and the year of 1750, whose road courses are sought
/// on every thread, held a frame up three times as long at the top speed as
/// paused (the frame recorder's `work_ms`, 62 against 24 ms in the middle,
/// planet 7, on a busy machine; docs/DEVLOG.md, 21 December 2026).
///
/// On Windows and Linux; elsewhere it does nothing. `ISOSTATE_BEHIND=off`
/// leaves every thread at the normal priority, as before, to measure against;
/// `ISOSTATE_BEHIND=all` puts the viewer's scenery behind too.
pub fn behind() {
    if std::env::var("ISOSTATE_BEHIND").is_ok_and(|v| v == "off") {
        return;
    }
    WINDOW.store(true, Ordering::Relaxed);
    step_back();
}

/// The thread this is called on, a step below the normal priority (`behind`).
fn step_back() {
    #[cfg(windows)]
    {
        // kernel32's own: THREAD_PRIORITY_BELOW_NORMAL is -1
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        unsafe {
            SetThreadPriority(GetCurrentThread(), -1);
        }
    }
    #[cfg(target_os = "linux")]
    {
        // a thread's own niceness: 5, about what a step below normal is on Windows
        unsafe extern "C" {
            fn setpriority(which: i32, who: u32, prio: i32) -> i32;
            fn gettid() -> i32;
        }
        unsafe {
            setpriority(0, gettid() as u32, 5);
        }
    }
}

/// A pool of `n` threads, made the first time a test asks for one of that
/// size and kept for the process, as the core's own is.
fn of_size(n: usize) -> &'static rayon::ThreadPool {
    static MADE: Mutex<Vec<(usize, &'static rayon::ThreadPool)>> = Mutex::new(Vec::new());
    let mut all = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&(_, p)) = all.iter().find(|(k, _)| *k == n) {
        return p;
    }
    let p: &'static rayon::ThreadPool = Box::leak(Box::new(made(n)));
    all.push((n, p));
    p
}

/// FOR THE TESTS: `f`, with the searches this thread asks of the core's
/// threads worked out on a pool of `n` of their own, and held to their rule
/// as they go (`checked`). Other threads keep the core's own pool.
pub fn with<R>(n: usize, f: impl FnOnce() -> R) -> R {
    asked(Asked { pool: of_size(n.max(1)), in_turn: false }, f)
}

/// FOR THE TESTS: `f`, with this thread's searches worked out on one thread
/// of their own, and the roads' courses sought one after another in the
/// links' order, each on the roads the last left, as they were before the
/// threads (`courses::find`); held to their rule as they go (`checked`).
pub fn in_turn<R>(f: impl FnOnce() -> R) -> R {
    asked(Asked { pool: of_size(1), in_turn: true }, f)
}

fn asked<R>(a: Asked, f: impl FnOnce() -> R) -> R {
    // (put back as it was when `f` ends, or unwinds)
    struct Back(Option<Asked>);
    impl Drop for Back {
        fn drop(&mut self) {
            ASKED.with(|c| c.set(self.0));
        }
    }
    let _back = Back(ASKED.with(|c| c.replace(Some(a))));
    f()
}

/// Whether this thread's roads' courses are sought one after another (`in_turn`).
pub(crate) fn sought_in_turn() -> bool {
    ASKED.with(Cell::get).is_some_and(|a| a.in_turn)
}

/// Whether the year's searches are held, as they go, to the rule that keeps
/// the game the same on any number of threads (`courses::find`): in a debug
/// build, and on a thread a test asked a pool of (`with`, `in_turn`).
pub(crate) fn checked() -> bool {
    cfg!(debug_assertions) || ASKED.with(Cell::get).is_some()
}
