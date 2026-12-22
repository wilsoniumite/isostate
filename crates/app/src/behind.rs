//! Can anybody see the window? Behind another window the game draws next to nothing and is
//! silent (design page 21, "It leaves the computer in peace"). On a second screen, in plain
//! view and without the keyboard, it goes on: "a run left going on a second screen keeps
//! drawing the eye back" (page 1).
//!
//! macOS, X11 and some Wayland desktops tell a window when it is covered. Windows does not,
//! so there a few points of it are asked which window lies on top.

use winit::window::Window;

/// How much of the player's attention the window has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// In front, with the keyboard.
    Front,
    /// In view, while something else is being worked with.
    Beside,
    /// Covered or put away.
    Behind,
}

/// What the window has been told so far.
#[derive(Clone, Copy, Debug)]
pub struct Told { pub focused: bool, pub occluded: bool, pub empty: bool }

pub fn seen(window: &Window, told: Told) -> Seen {
    if told.empty || told.occluded || window.is_minimized() == Some(true) { return Seen::Behind; }
    if told.focused { return Seen::Front; }
    if covered(window) { Seen::Behind } else { Seen::Beside }
}

#[cfg(target_os = "windows")]
fn covered(window: &Window) -> bool {
    use core::ffi::c_void;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point { x: i32, y: i32 }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn WindowFromPoint(at: Point) -> *mut c_void;
        fn GetAncestor(window: *mut c_void, which: u32) -> *mut c_void;
    }
    /// The window that is no part of another.
    const ROOT: u32 = 2;

    let Ok(handle) = window.window_handle() else { return false };
    let RawWindowHandle::Win32(mine) = handle.as_raw() else { return false };
    let mine = mine.hwnd.get();
    let (Ok(corner), size) = (window.inner_position(), window.inner_size()) else { return false };
    // Sixteen points, a little inside the edges. A gap narrower than that is not worth
    // sixty pictures a second.
    for i in 0..16 {
        let along = |n: i32, of: u32| (of as i32) * (2 * n + 1) / 8;
        let at = Point { x: corner.x + along(i % 4, size.width), y: corner.y + along(i / 4, size.height) };
        // SAFETY: both functions take any point and any window, and give back null where
        // there is none.
        let top = unsafe {
            let there = WindowFromPoint(at);
            if there.is_null() { there } else { GetAncestor(there, ROOT) }
        };
        if top as isize == mine { return false; }
    }
    true
}

/// Elsewhere the window is told, by `Occluded`.
#[cfg(not(target_os = "windows"))]
fn covered(_: &Window) -> bool { false }
