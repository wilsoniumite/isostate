//! The game's icon on its windows, on Windows. build.rs puts `assets/icon.ico`
//! in the program (Lexi's picture of a falu-red house beside a thatched
//! cottage, 30 November 2026), and Explorer, a shortcut and a button pinned to
//! the taskbar show it from there. A window's own icon is another thing: winit
//! leaves it empty, so the title bar and Alt+Tab would show Windows' blank one.
//! So each window the game opens is given the program's icon once, as soon as
//! it stands: the small one for its title bar and the large one for Alt+Tab and
//! the taskbar, each at the size Windows wants on that window's screen.
//! Elsewhere this does nothing.

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    #[cfg(windows)]
    app.add_systems(Update, on_windows::give_icon);
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
mod on_windows {
    use bevy::ecs::system::NonSendMarker;
    use bevy::prelude::*;
    use bevy::window::RawHandleWrapper;

    /// The number build.rs gives the icon among the program's resources (`ICON_GROUP` there).
    const ICON_GROUP: usize = 1;
    /// The class winit registers a window under when the window is not named,
    /// as none of the viewer's are. winit's hidden helper window and the
    /// keyboard's (IME) windows on the same thread are of other classes.
    const WINIT_CLASS: &str = "Window Class";

    const WM_GETICON: u32 = 0x007F;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const IMAGE_ICON: u32 = 1;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;

    type Hwnd = isize;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumThreadWindows(thread: u32, each: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>, param: isize) -> i32;
        fn GetClassNameW(hwnd: Hwnd, name: *mut u16, len: i32) -> i32;
        fn SendMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn LoadImageW(module: isize, name: *const u16, kind: u32, cx: i32, cy: i32, load: u32) -> isize;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        safe fn GetCurrentThreadId() -> u32;
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    /// When a window has just been made, each of winit's windows on this thread
    /// that has no icon yet is given the program's. It runs on the main thread,
    /// where winit makes and keeps its windows.
    pub fn give_icon(_main_thread: NonSendMarker, made: Query<(), Added<RawHandleWrapper>>) {
        if made.is_empty() {
            return;
        }
        // SAFETY: a Win32 call over this thread's own windows, with a callback of the signature it takes.
        unsafe {
            EnumThreadWindows(GetCurrentThreadId(), Some(each), 0);
        }
    }

    /// One of the thread's windows: given the icon if it is winit's and has none.
    /// Always goes on to the next window.
    unsafe extern "system" fn each(hwnd: Hwnd, _: isize) -> i32 {
        let mut class = [0u16; 64];
        // SAFETY: the buffer is as long as said, and the window is this thread's, alive while it is listed.
        let n = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
        if String::from_utf16_lossy(&class[..n.max(0) as usize]) != WINIT_CLASS {
            return 1;
        }
        // SAFETY: as above; the icons loaded are the program's own and live as long as it does.
        unsafe {
            if SendMessageW(hwnd, WM_GETICON, ICON_BIG, 0) != 0 {
                return 1;
            }
            let program = GetModuleHandleW(std::ptr::null());
            let dpi = match GetDpiForWindow(hwnd) {
                0 => 96,
                d => d,
            };
            for (which, wide, high) in [(ICON_SMALL, SM_CXSMICON, SM_CYSMICON), (ICON_BIG, SM_CXICON, SM_CYICON)] {
                // the resource by its number (what MAKEINTRESOURCE makes), at the size this screen wants
                let name = std::ptr::without_provenance::<u16>(ICON_GROUP);
                let icon = LoadImageW(program, name, IMAGE_ICON, GetSystemMetricsForDpi(wide, dpi), GetSystemMetricsForDpi(high, dpi), 0);
                if icon != 0 {
                    SendMessageW(hwnd, WM_SETICON, which, icon);
                }
            }
        }
        1
    }
}
