//! The log, and what is done when the program breaks.
//!
//! A fault anywhere is written into a file of its own with all that helps to find it. A
//! part of the world that breaks down is caught by `game`, which stops the date and lets the
//! screens say so. When the thread that draws breaks there is no screen left to say anything
//! on: then the game is kept, and a box of the computer's own tells the player what
//! happened, where it is written, and what to do.

use base::{Arg, Said};
use std::backtrace::Backtrace;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use ui::{Named, Words};

/// Lines of the last while, kept in memory so that a fault can be written with what came
/// before it.
static LAST: Mutex<Vec<String>> = Mutex::new(Vec::new());
static WRITTEN: Mutex<Option<PathBuf>> = Mutex::new(None);
static FAULTS: AtomicU64 = AtomicU64::new(0);
const REMEMBERED: usize = 200;

pub struct Log { file: Option<std::fs::File>, begun: Instant }

impl Log {
    /// A new log for this run. The one before is kept beside it.
    #[allow(clippy::disallowed_methods)]
    pub fn open(folder: &Path) -> Log {
        let path = folder.join("log.txt");
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::rename(&path, folder.join("log.before.txt"));
        let file = OpenOptions::new().create(true).write(true).truncate(true).open(&path).ok();
        Log { file, begun: Instant::now() }
    }

    pub fn line(&mut self, text: &str) {
        let line = format!("{:9.2}  {text}", self.begun.elapsed().as_secs_f64());
        // Seen by whoever started the program from a terminal, and by nobody else.
        eprintln!("{line}");
        if let Some(file) = &mut self.file { let _ = writeln!(file, "{line}"); }
        let mut last = lock(&LAST);
        if last.len() == REMEMBERED { last.remove(0); }
        last.push(line);
    }
}

/// From here on every fault is written down in this folder.
pub fn watch(folder: &Path) {
    let folder = folder.join("faults");
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let what = info.payload_as_str().unwrap_or("no word of what");
        let place = info.location().map_or("an unknown place".to_string(), |l| l.to_string());
        let thread = std::thread::current().name().unwrap_or("a thread without a name").to_string();
        let text = format!(
            "Isolated State {} broke down.\n\nWhat:   {what}\nWhere:  {place}\nThread: {thread}\nSystem: {} {}\n\nThe last lines of the log:\n{}\n\n{}\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            lock(&LAST).join("\n"),
            Backtrace::force_capture(),
        );
        let n = FAULTS.fetch_add(1, Ordering::Relaxed);
        // A part that breaks every day would fill the disc.
        if n < 20 {
            let path = folder.join(format!("fault-{}-{n}.txt", seconds_now()));
            if std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&path, text)).is_ok() { *lock(&WRITTEN) = Some(path); }
        }
        before(info);
    }));
}

/// Where the last fault was written.
pub fn written() -> Option<PathBuf> { lock(&WRITTEN).clone() }

fn lock<T>(at: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { at.lock().unwrap_or_else(|broken| broken.into_inner()) }

#[allow(clippy::disallowed_methods)]
fn seconds_now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Names written out in the argument itself: a path, what somebody said.
struct AsWritten;
impl Named for AsWritten {
    fn name(&self, arg: &Arg) -> Option<String> { if let Arg::Name(name) = arg { Some(name.clone()) } else { None } }
}

pub fn say(words: &Words, key: &'static str, with: &[&str]) -> String {
    let said = with.iter().fold(Said::new(key), |said, w| said.with(Arg::Name(w.to_string())));
    words.say(&said, &AsWritten)
}

/// The program has to end. Says so in a box of the computer's own.
pub fn tell(words: &Words, body: &str) {
    let title = say(words, "app.fault.title", &[]);
    eprintln!("{title}: {body}");
    show(&title, body);
}

#[cfg(target_os = "windows")]
fn show(title: &str, body: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut core::ffi::c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    /// A red sign, one button, in front of everything.
    const KIND: u32 = 0x10 | 0x1_0000;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (title, body) = (wide(title), wide(body));
    // SAFETY: both texts end with a nought and live until the box is closed, and no window
    // is named.
    unsafe { MessageBoxW(core::ptr::null_mut(), body.as_ptr(), title.as_ptr(), KIND) };
}

#[cfg(target_os = "macos")]
fn show(title: &str, body: &str) {
    // The two texts go in as arguments, so nothing in them can be taken for a command.
    let script = "on run argv\ndisplay dialog (item 2 of argv) with title (item 1 of argv) buttons {\"OK\"} default button 1 with icon stop\nend run";
    let _ = std::process::Command::new("osascript").args(["-e", script, title, body]).status();
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn show(title: &str, body: &str) {
    let plain = body.replace('&', "&amp;").replace('<', "&lt;");
    let ways: [(&str, Vec<String>); 3] = [
        ("zenity", vec!["--error".into(), format!("--title={title}"), format!("--text={plain}")]),
        ("kdialog", vec!["--title".into(), title.into(), "--error".into(), plain.clone()]),
        ("xmessage", vec!["-center".into(), body.into()]),
    ];
    for (program, args) in ways {
        // The first that is there will do.
        if std::process::Command::new(program).args(args).status().is_ok() { return; }
    }
}

/// The day on which the world stopped, and all that was found wrong with it: for the log, and for whoever tries things alone.
pub fn why_stopped(why: &world::Stopped) -> String {
    let what: Vec<String> = why.faults.iter().map(|f| f.what.clone()).chain(why.others.iter().cloned()).collect();
    format!("the world stopped on {}: {}", crate::alone::names::written(why.day), what.join("; "))
}
