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
//! A test plays a history on a pool of the size it asks for (`with`), or with
//! the roads' courses sought one after another as they were before the
//! threads (`in_turn`), and holds that every year comes out the same to the
//! byte (tests/threads.rs). There, and in every debug build, each link's
//! search is held to the rule that makes it so as it goes (`checked`,
//! `courses::find`).

use std::cell::Cell;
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
    POOL.get_or_init(|| {
        let machine = std::thread::available_parallelism().map_or(4, |n| n.get());
        let n = std::env::var("ISOSTATE_THREADS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n > 0).unwrap_or(machine.saturating_sub(1).max(1));
        made(n)
    })
}

fn made(n: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("isostate-core {i}")).build().expect("the core's threads")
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
