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

use std::sync::OnceLock;

/// The pool, made the first time it is asked for.
pub fn pool() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let machine = std::thread::available_parallelism().map_or(4, |n| n.get());
        let n = std::env::var("ISOSTATE_THREADS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|&n| n > 0).unwrap_or(machine.saturating_sub(1).max(1));
        rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("isostate-core {i}")).build().expect("the core's threads")
    })
}
