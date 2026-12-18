//! Where the program's words go when it has no window of text of its own.
//!
//! A release build on Windows is a program with no console
//! (`windows_subsystem = "windows"` at the head of main.rs), so that opening
//! the game shows no command prompt behind it. Its words still go somewhere:
//!
//! - where whoever started it took them (a script, the release kit's trial,
//!   `> file`), they go there, as before;
//! - started from a command prompt or a terminal, they go to that prompt
//!   (`--help`, `--script`, `--view` and `--shots` print there; the prompt
//!   does not wait for the game, so its words come under the next prompt);
//! - started with a double click, they go to `log.txt` in the saves folder,
//!   begun afresh each time. A game the start page opens is started with the
//!   same file, and adds to it.
//!
//! A debug build, and every build off Windows, is left as it is.

/// Send standard output and standard error where the list above says. Called first thing.
pub fn take_words() {
    #[cfg(all(windows, not(debug_assertions)))]
    windows::take_words();
}

#[cfg(all(windows, not(debug_assertions)))]
mod windows {
    use std::os::windows::io::IntoRawHandle;

    type Handle = *mut core::ffi::c_void;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;
    const ATTACH_PARENT_PROCESS: u32 = -1i32 as u32;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> Handle;
        fn SetStdHandle(which: u32, handle: Handle) -> i32;
        fn AttachConsole(process: u32) -> i32;
    }

    /// Whether the handle goes somewhere.
    fn open(h: Handle) -> bool {
        !h.is_null() && h != INVALID_HANDLE_VALUE
    }

    pub fn take_words() {
        // SAFETY: plain calls to the system on the process's own standard handles
        let (out, err) = unsafe { (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE)) };
        if open(out) && open(err) {
            return;
        }
        // the prompt it was started from, if any; else the log file
        // SAFETY: as above
        let to = if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0 {
            // (read as well as written, so that the standard library knows it for a console)
            std::fs::OpenOptions::new().read(true).write(true).open("CONOUT$").ok()
        } else {
            let folder = crate::saves::folder();
            let _ = std::fs::create_dir_all(&folder);
            std::fs::File::create(folder.join("log.txt")).ok()
        };
        let Some(file) = to else { return };
        // (the handle is kept for the life of the program)
        let h = file.into_raw_handle() as Handle;
        // SAFETY: `h` is a handle this process owns and never closes
        unsafe {
            if !open(out) {
                SetStdHandle(STD_OUTPUT_HANDLE, h);
            }
            if !open(err) {
                SetStdHandle(STD_ERROR_HANDLE, h);
            }
        }
    }
}
