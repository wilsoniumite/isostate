//! The core's threads stand where the year's own thread stands
//! (`threads::behind`): at the normal priority in a program that draws no
//! window, and a step below it from the moment a thread of the program is put
//! behind a window's frame, as the game's window puts the year's.
//!
//! Until 21 December 2026 the core's pool stood behind in every program, and a
//! history played with no window on a machine full of other work waited on
//! threads that all of that work came before: planet 7's year 1951 took 13.5 s
//! of processor and 169 s by the clock, against 13.7 s with every thread at the
//! normal priority (docs/DEVLOG.md, 21 December 2026).
//!
//! A program of its own, since a thread put behind is put behind for the whole
//! program: nothing else may share its pool. With `ISOSTATE_BEHIND=off`, the
//! switch that leaves every thread where it was, it holds that nothing moves.

use isostate_core::threads;

/// The priority of the thread this is called on, as its system counts it: on
/// Windows its steps from the normal (-1 where `threads::behind` has put it),
/// on Linux its niceness (5 there), elsewhere nought.
fn standing() -> i32 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn GetThreadPriority(thread: *mut std::ffi::c_void) -> i32;
        }
        unsafe { GetThreadPriority(GetCurrentThread()) }
    }
    #[cfg(target_os = "linux")]
    {
        unsafe extern "C" {
            fn getpriority(which: i32, who: u32) -> i32;
            fn gettid() -> i32;
        }
        unsafe { getpriority(0, gettid() as u32) }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        0
    }
}

/// How far below the normal priority the thread this is called on stands: 0
/// at the normal, -1 where `threads::behind` has put it.
fn steps() -> i32 {
    let at = standing();
    if cfg!(target_os = "linux") {
        if at >= 5 { -1 } else { 0 }
    } else {
        at
    }
}

#[test]
fn the_cores_threads_go_behind_with_the_years_own_thread_and_not_before() {
    // (a program started below the normal priority already, as under `nice`, has no
    // step left to tell apart)
    if standing() != 0 {
        eprintln!("behind: this program was started at {} and not at the normal priority; nothing held", standing());
        return;
    }
    let off = std::env::var("ISOSTATE_BEHIND").is_ok_and(|v| v == "off");
    let behind = if off || !cfg!(any(windows, target_os = "linux")) { 0 } else { -1 };
    // a program with no window: the thread that plays the year (this one) and every
    // one of the core's threads at the normal priority, the year waiting on its equals
    assert_eq!(steps(), 0, "the thread that asks");
    let n = threads::pool().current_num_threads();
    assert_eq!(threads::pool().broadcast(|_| steps()), vec![0; n], "the core's threads, with no thread put behind");
    assert_eq!(threads::with(3, || threads::pool().broadcast(|_| steps())), vec![0; 3], "a pool a test asked for");
    // the window puts the year's own thread behind its frame before the year's first
    // work, and the core's threads follow it at the next work asked of them
    let (year, pool) = std::thread::spawn(|| {
        threads::behind();
        (steps(), threads::pool().broadcast(|_| steps()))
    })
    .join()
    .expect("the year's thread");
    assert_eq!(year, behind, "the year's own thread, put behind");
    assert_eq!(pool, vec![behind; n], "the core's threads, once a thread is put behind");
    // they stay there, whoever asks work of them, and a pool made from now on begins there
    assert_eq!(threads::pool().broadcast(|_| steps()), vec![behind; n], "the core's threads, asked from another thread");
    assert_eq!(threads::with(5, || threads::pool().broadcast(|_| steps())), vec![behind; 5], "a pool made afterwards");
    // the thread that was never put behind (the window's own, in the game) is where it was
    assert_eq!(steps(), 0, "a thread never put behind");
}
