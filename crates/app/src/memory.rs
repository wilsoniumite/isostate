//! Where the program has its memory from, how much it has, and how often it asks for some.
//!
//! **Why not simply from the system.** A day asks for memory some tens of thousands of times,
//! from all threads at once. On Windows they all stand at one counter, and whatever is larger
//! than some thousand bytes is given back to the computer and fetched again, wiped clean, each
//! time. On eight threads the costs of a town took more than twice as long as on one.
//!
//! **What instead.** Each thread has drawers of its own, one for each size, and puts back
//! into them whatever it is done with, whoever had it first. Two handfuls are kept in a
//! drawer; what is over goes to a chest that all share, a handful at a time, and comes back
//! from there. What the program once had it keeps for its next use. Anything above an
//! eighth of a mebibyte, and what has to lie at a round address, still comes from the system.
//!
//! It changes where a thing lies and never what is worked out.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;
#[cfg(target_os = "macos")]
use lock::Mutex;
#[cfg(not(target_os = "macos"))]
use std::sync::Mutex;
use std::sync::PoisonError;

/// On a Mac the lock of the standard library asks for memory the first time it is taken, and whoever is asked for
/// memory is us: the program called itself until its stack was full, before it had done anything at all
/// (25 December 2026). This one is a flag and nothing else. It is held for two or three steps, so whoever
/// finds it taken looks again, and after some looks lets others go first.
#[cfg(target_os = "macos")]
mod lock {
    use std::cell::UnsafeCell;
    use std::ops::{Deref, DerefMut};
    use std::sync::atomic::{AtomicBool, Ordering};

    pub struct Mutex<T> { taken: AtomicBool, what: UnsafeCell<T> }
    pub struct Held<'a, T>(&'a Mutex<T>);

    // SAFETY: what lies in it is only reached through `Held`, and there is one of those at a time.
    unsafe impl<T: Send> Sync for Mutex<T> {}

    impl<T> Mutex<T> {
        pub const fn new(what: T) -> Mutex<T> { Mutex { taken: AtomicBool::new(false), what: UnsafeCell::new(what) } }
        /// It never fails, and is written as the other one so that whoever takes it need not know which it is.
        pub fn lock(&self) -> Result<Held<'_, T>, std::sync::PoisonError<Held<'_, T>>> {
            let mut looks = 0u32;
            while self.taken.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
                looks += 1;
                if looks % 64 == 0 { std::thread::yield_now() } else { std::hint::spin_loop() }
            }
            Ok(Held(self))
        }
    }
    impl<T> Deref for Held<'_, T> {
        type Target = T;
        // SAFETY: whoever has this holds the lock.
        fn deref(&self) -> &T { unsafe { &*self.0.what.get() } }
    }
    impl<T> DerefMut for Held<'_, T> {
        // SAFETY: as above.
        fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.0.what.get() } }
    }
    impl<T> Drop for Held<'_, T> {
        fn drop(&mut self) { self.0.taken.store(false, Ordering::Release); }
    }
}

/// The memory of a program: `#[global_allocator] static MEMORY: Memory = Memory;`
pub struct Memory;

/// Larger pieces come from the system.
const LARGEST: usize = 1 << 17;
/// Eight sizes up to 128 bytes, then four to each doubling.
const SIZES: usize = 48;
/// What everything lies at a multiple of.
const LIES_AT: usize = 16;
/// Bytes in a handful, if that is not too many pieces.
const HANDFUL: usize = 1 << 14;
/// Bytes a thread fetches at once, to cut up.
const SHEET: usize = 1 << 20;

/// Which drawer a piece of so many bytes belongs in.
#[inline]
fn drawer(bytes: usize) -> usize {
    if bytes <= 128 {
        return bytes.saturating_sub(1) / LIES_AT;
    }
    let below = bytes - 1;
    let doubling = below.ilog2() as usize;
    8 + (doubling - 7) * 4 + ((below >> (doubling - 2)) & 3)
}

/// Bytes of a piece in a drawer.
#[inline]
const fn bytes_in(drawer: usize) -> usize {
    if drawer < 8 { (drawer + 1) * LIES_AT } else { (5 + (drawer - 8) % 4) << (5 + (drawer - 8) / 4) }
}

/// Pieces in a handful.
#[inline]
const fn handful(drawer: usize) -> u32 {
    let n = HANDFUL / bytes_in(drawer);
    if n < 1 { 1 } else if n > 256 { 256 } else { n as u32 }
}

/// A piece nobody uses. What is written in it leads on.
struct Free {
    next: *mut Free,
    /// In the first of a handful that lies in the chest: the first of the next handful.
    behind: *mut Free,
}

#[derive(Clone, Copy)]
struct Drawer {
    open: *mut Free,
    many: u32,
    /// A whole handful, or none.
    spare: *mut Free,
    /// Pieces that were never used yet, one behind the other.
    fresh: *mut u8,
    left: u32,
}

struct Desk {
    drawers: [Drawer; SIZES],
    /// What is left of the sheet that is being cut up.
    sheet: *mut u8,
    left: usize,
    /// Somebody clears the desk when its thread ends.
    minded: bool,
    /// The thread is ending: nothing is kept here any more.
    closed: bool,
}

thread_local! {
    static DESK: UnsafeCell<Desk> = const {
        UnsafeCell::new(Desk {
            drawers: [Drawer { open: null_mut(), many: 0, spare: null_mut(), fresh: null_mut(), left: 0 }; SIZES],
            sheet: null_mut(),
            left: 0,
            minded: false,
            closed: false,
        })
    };
    static ASKED: Cell<u64> = const { Cell::new(0) };
    static CLEARS: Clears = const { Clears };
}

/// The first handful in the chest, by size. Numbers and not pointers, so that threads may
/// hand them on; each is the address of a piece that nobody else knows of.
static CHEST: [Mutex<usize>; SIZES] = [const { Mutex::new(0) }; SIZES];

/// A sheet that a thread had begun to cut up when it ended, and how much is left of it, for
/// the next that begins one.
static LEFT: Mutex<(usize, usize)> = Mutex::new((0, 0));

fn put_in_chest(drawer: usize, handful: *mut Free) {
    let mut chest = CHEST[drawer].lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: the piece is free and large enough for two addresses.
    unsafe { (*handful).behind = *chest as *mut Free };
    *chest = handful as usize;
}

fn take_from_chest(drawer: usize) -> *mut Free {
    let mut chest = CHEST[drawer].lock().unwrap_or_else(PoisonError::into_inner);
    let first = *chest as *mut Free;
    if !first.is_null() {
        // SAFETY: whatever lies in the chest was put there by `put_in_chest`.
        *chest = unsafe { (*first).behind } as usize;
    }
    first
}

impl Desk {
    #[inline]
    fn take(&mut self, size: usize) -> *mut u8 {
        let d = &mut self.drawers[size];
        let first = d.open;
        if first.is_null() {
            return self.take_further(size);
        }
        // SAFETY: a piece in a drawer is free, and says where the next one is.
        d.open = unsafe { (*first).next };
        d.many = d.many.saturating_sub(1);
        first.cast()
    }

    fn take_further(&mut self, size: usize) -> *mut u8 {
        let d = &mut self.drawers[size];
        d.many = 0;
        if d.left == 0 {
            let more = if d.spare.is_null() { take_from_chest(size) } else { std::mem::replace(&mut d.spare, null_mut()) };
            if !more.is_null() {
                // SAFETY: as in `take`.
                d.open = unsafe { (*more).next };
                d.many = handful(size) - 1;
                return more.cast();
            }
            let run = self.cut(size);
            let d = &mut self.drawers[size];
            (d.fresh, d.left) = run;
        }
        let d = &mut self.drawers[size];
        if d.left == 0 {
            return null_mut();
        }
        let piece = d.fresh;
        d.left -= 1;
        // SAFETY: the run is `left` pieces long; behind the last one the address is not used.
        d.fresh = unsafe { piece.add(bytes_in(size)) };
        piece
    }

    /// A run of new pieces, and how many. None when the computer has no more memory.
    #[cold]
    fn cut(&mut self, size: usize) -> (*mut u8, u32) {
        let (many, bytes) = (handful(size), handful(size) as usize * bytes_in(size));
        if bytes > HANDFUL {
            return (from_system(bytes), many);
        }
        if self.left < bytes {
            // What was left of the old one is too little to mind.
            let (sheet, left) = std::mem::take(&mut *LEFT.lock().unwrap_or_else(PoisonError::into_inner));
            (self.sheet, self.left) = if left >= bytes { (sheet as *mut u8, left) } else { (from_system(SHEET), SHEET) };
            if self.sheet.is_null() {
                self.left = 0;
                return (null_mut(), 0);
            }
        }
        let run = self.sheet;
        self.left -= bytes;
        // SAFETY: there were at least so many bytes left.
        self.sheet = unsafe { run.add(bytes) };
        (run, many)
    }

    #[inline]
    fn put(&mut self, size: usize, piece: *mut Free) {
        let d = &mut self.drawers[size];
        // SAFETY: whoever puts it back has no more use for it.
        unsafe { (*piece).next = d.open };
        d.open = piece;
        d.many += 1;
        if d.many >= handful(size) || self.closed {
            self.put_further(size);
        }
    }

    fn put_further(&mut self, size: usize) {
        let closed = self.closed;
        let d = &mut self.drawers[size];
        if closed {
            put_in_chest(size, d.open);
        } else {
            if !d.spare.is_null() { put_in_chest(size, d.spare); }
            d.spare = d.open;
        }
        d.open = null_mut();
        d.many = 0;
    }
}

fn from_system(bytes: usize) -> *mut u8 {
    // SAFETY: the size is not nought and the address a power of two.
    unsafe { System.alloc(Layout::from_size_align_unchecked(bytes, LIES_AT)) }
}

/// Puts everything on a thread's desk into the chest when the thread ends.
struct Clears;

impl Drop for Clears {
    fn drop(&mut self) {
        with_desk(|desk| {
            desk.closed = true;
            for (size, d) in desk.drawers.iter_mut().enumerate() {
                while d.left > 0 {
                    let piece: *mut Free = d.fresh.cast();
                    // SAFETY: as in `take_further`, and nobody ever had these.
                    unsafe {
                        (*piece).next = d.open;
                        d.fresh = d.fresh.add(bytes_in(size));
                    }
                    d.open = piece;
                    d.left -= 1;
                }
                for list in [d.open, d.spare] {
                    if !list.is_null() { put_in_chest(size, list); }
                }
                (d.open, d.spare, d.many) = (null_mut(), null_mut(), 0);
            }
            let mut left = LEFT.lock().unwrap_or_else(PoisonError::into_inner);
            if desk.left > left.1 { *left = (desk.sheet as usize, desk.left); }
            (desk.sheet, desk.left) = (null_mut(), 0);
        });
    }
}

#[inline]
fn with_desk<R>(what: impl FnOnce(&mut Desk) -> R) -> R {
    // SAFETY: the desk belongs to this thread alone, nothing that is done with it asks for
    // memory, and nothing in it is let go of when the thread ends, so it is there to the end.
    DESK.with(|desk| what(unsafe { &mut *desk.get() }))
}

/// Has somebody clear this thread's desk at its end. To ask for that takes memory itself, so
/// it is noted first that it has been asked for.
#[cold]
fn mind() {
    with_desk(|desk| desk.minded = true);
    let _ = CLEARS.try_with(|_| {});
}

#[inline]
fn ours(what: &Layout) -> bool { what.size() <= LARGEST && what.align() <= LIES_AT }

/// How often this thread has asked for memory while the stopwatch ran.
pub fn asked() -> u64 { ASKED.with(Cell::get) }

#[inline]
fn count() {
    if base::watch::runs() { ASKED.with(|n| n.set(n.get() + 1)); }
}

// SAFETY: a piece is as large as its drawer, which is at least what was asked for, and lies at
// a multiple of sixteen, as sheets do and every size is. It is in one list or in one hand.
// Whether it is ours follows from its layout, which is the same when it comes back.
unsafe impl GlobalAlloc for Memory {
    #[inline]
    unsafe fn alloc(&self, what: Layout) -> *mut u8 {
        count();
        if !ours(&what) {
            return unsafe { System.alloc(what) };
        }
        let (piece, minded) = with_desk(|desk| (desk.take(drawer(what.size())), desk.minded));
        if !minded { mind(); }
        piece
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, what: Layout) -> *mut u8 {
        if !ours(&what) {
            count();
            return unsafe { System.alloc_zeroed(what) };
        }
        let piece = unsafe { self.alloc(what) };
        if !piece.is_null() { unsafe { piece.write_bytes(0, what.size()) }; }
        piece
    }

    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, what: Layout) {
        if !ours(&what) {
            return unsafe { System.dealloc(at, what) };
        }
        with_desk(|desk| desk.put(drawer(what.size()), at.cast()));
    }

    #[inline]
    unsafe fn realloc(&self, at: *mut u8, what: Layout, bytes: usize) -> *mut u8 {
        // SAFETY: the caller promises that so many bytes at this address can be had.
        let new = unsafe { Layout::from_size_align_unchecked(bytes, what.align()) };
        match (ours(&what), ours(&new)) {
            (true, true) if drawer(what.size()) == drawer(bytes) => at,
            (false, false) => {
                count();
                unsafe { System.realloc(at, what, bytes) }
            }
            _ => {
                let to = unsafe { self.alloc(new) };
                if !to.is_null() {
                    unsafe {
                        std::ptr::copy_nonoverlapping(at, to, what.size().min(bytes));
                        self.dealloc(at, what);
                    }
                }
                to
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Every size finds a drawer that holds it, and none is too large for its drawer's
    /// neighbour below.
    #[test]
    fn drawers_fit() {
        for bytes in 1..=LARGEST {
            let d = drawer(bytes);
            assert!(d < SIZES && bytes <= bytes_in(d) && bytes_in(d) % LIES_AT == 0);
            assert!(d == 0 || bytes > bytes_in(d - 1));
        }
    }

    /// Pieces that go round among threads keep what was written in them.
    #[test]
    fn nobody_is_given_what_another_has() {
        let hand_on = |seed: usize| {
            let mut kept: Vec<(*mut u8, Layout, u8)> = Vec::new();
            for i in 0..200_000usize {
                let n = (i * 7919 + seed * 104_729) % 100_003;
                if n % 3 == 0 && !kept.is_empty() {
                    let (at, what, mark) = kept.swap_remove(n % kept.len());
                    // SAFETY: it came from `Memory` with this layout and is let go of once.
                    unsafe {
                        assert!((0..what.size()).step_by(97).all(|k| *at.add(k) == mark));
                        Memory.dealloc(at, what);
                    }
                } else if kept.len() < 500 {
                    let what = Layout::from_size_align(1 + n % (1 << (4 + n % 14)), 8).unwrap();
                    // SAFETY: the size is not nought.
                    let at = unsafe { Memory.alloc(what) };
                    assert!(!at.is_null() && at as usize % LIES_AT == 0);
                    unsafe { at.write_bytes(n as u8, what.size()) };
                    kept.push((at, what, n as u8));
                }
            }
            for (at, what, _) in kept { unsafe { Memory.dealloc(at, what) }; }
        };
        std::thread::scope(|s| for t in 0..8 { s.spawn(move || hand_on(t)); });
    }
}
