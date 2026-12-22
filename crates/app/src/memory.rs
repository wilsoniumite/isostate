//! How much memory the program has, and how often it asks for some. For the stopwatch.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// The system's own memory, with a count of how often each thread asks for some while the
/// stopwatch runs. While it does not, that is one look at a flag.
pub struct Counted;

thread_local! {
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

/// How often this thread has asked for memory while the stopwatch ran.
pub fn asked() -> u64 { ASKED.try_with(Cell::get).unwrap_or(0) }

#[inline]
fn count() {
    if base::watch::runs() {
        // A thread that is ending has nothing to count on any more.
        let _ = ASKED.try_with(|n| n.set(n.get() + 1));
    }
}

// SAFETY: every call goes on to the system's allocator as it came.
unsafe impl GlobalAlloc for Counted {
    #[inline]
    unsafe fn alloc(&self, what: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(what) }
    }
    #[inline]
    unsafe fn alloc_zeroed(&self, what: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc_zeroed(what) }
    }
    #[inline]
    unsafe fn realloc(&self, at: *mut u8, what: Layout, new: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(at, what, new) }
    }
    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, what: Layout) { unsafe { System.dealloc(at, what) } }
}

/// Bytes this program has in the computer's memory now, and the most it ever had. None where
/// the system does not say.
#[cfg(target_os = "windows")]
pub fn held() -> Option<(u64, u64)> {
    use core::ffi::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Counters { size: u32, faults: u32, peak: usize, now: usize, others: [usize; 6] }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, size: u32) -> i32;
    }
    let mut c = Counters { size: size_of::<Counters>() as u32, ..Counters::default() };
    // SAFETY: the structure is the one the function names, and says its own size.
    let told = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.size) };
    (told != 0).then_some((c.now as u64, c.peak as u64))
}

#[cfg(target_os = "linux")]
pub fn held() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let of = |name: &str| text.lines().find_map(|l| l.strip_prefix(name)?.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()).map(|kb| kb * 1024);
    Some((of("VmRSS:")?, of("VmHWM:")?))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn held() -> Option<(u64, u64)> { None }
