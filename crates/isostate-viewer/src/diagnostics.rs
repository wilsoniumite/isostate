//! The log of a sitting, kept by the game itself for whoever looks afterwards
//! at how it went on the player's machine (Lexi, 16 December 2026: "just
//! naturally have it log diagnostics that [Local Claude] can easily find and
//! extract").
//!
//! A sitting is the start page and the games opened from it, one after
//! another, until the last window closes. It is kept in one file in the
//! folder of saved games, `logs/<day> <time it began, UTC>.txt` (on Windows
//! `%APPDATA%\Isolated State\matter-saves\logs`), and the newest twenty are kept. In
//! it:
//!
//! - at the head of each window: what it is, the build, the system and its
//!   processor's threads, the command line (without the program's own path),
//!   and the folder of saved games;
//! - everything the program writes to its standard error, each line with the
//!   time of day (UTC) it came: what the game says it does ("prepared the
//!   game in 127.0s"), and what the engine and the graphics card's driver say
//!   goes wrong; a line that goes back over itself (a progress line) as it
//!   last stood;
//! - in a game, a line a minute of how its frames went (`Meter`), and one at
//!   the end for the whole of it, with the exit;
//! - a fault (a panic), as it happens.
//!
//! What is written to standard error still goes where it went before, to the
//! console window where there is one: the log takes a copy on its way. A path
//! under the player's own folders is written as the variable that names the
//! folder (`%APPDATA%\Isolated State\matter-saves`), so a log can be passed on without
//! the player's name in it.
//!
//! Only a run somebody is at keeps a log: the start page's window, a game, a
//! recorded run or the showcase, not a run that takes pictures, runs a script
//! or is a tool (main.rs). And not one whose folder of saved games is named by
//! `ISOSTATE_SAVES`, as the tests' and the checks' are, unless `ISOSTATE_LOG=on`;
//! `ISOSTATE_LOG=off` keeps none at all.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How many logs are kept, the newest, the one being begun among them.
const KEPT: usize = 20;
/// The most a log is let grow to, in bytes: a sitting that writes more keeps its beginning, and
/// says that the rest was not kept.
const MOST: u64 = 16 << 20;
/// The line `sync` sends down standard error, and waits to see come out of the other end.
const MARK: &[u8] = b"\x01isostate: all written\x01\n";
/// A frame whose own time is over this is counted as a stall, in milliseconds.
const STALL_MS: f32 = 100.0;
/// How far back `lately` looks.
const LATELY: Duration = Duration::from_secs(10);

/// The sitting's log, once a window has begun it (`begin`).
static LOG: OnceLock<Log> = OnceLock::new();
/// The thread that copies standard error into the log.
static READER: OnceLock<std::thread::ThreadId> = OnceLock::new();
/// The lines of `note`, on their way to the thread that writes them (`write_notes`).
static NOTES: OnceLock<std::sync::mpsc::Sender<Note>> = OnceLock::new();
/// The frames' count, a minute at a time and for the whole window (`frame`).
static METER: Mutex<Option<Meter>> = Mutex::new(None);

/// What `write_notes` is sent.
enum Note {
    /// a line for the log, with the time it was said on it
    Line(String),
    /// word asked for once every line sent before it is written
    Written(std::sync::mpsc::Sender<()>),
}

struct Log {
    path: PathBuf,
    out: Mutex<Out>,
    /// standard error as it was before the log took it
    console: os::Console,
    /// `sync`'s marks: how many were sent and how many have come through
    marks: Mutex<(u64, u64)>,
    through: Condvar,
    ended: std::sync::atomic::AtomicBool,
    began: Instant,
}

struct Out {
    file: std::fs::File,
    written: u64,
    full: bool,
}

impl Out {
    fn put(&mut self, text: &str) {
        if self.full {
            return;
        }
        if self.written + text.len() as u64 > MOST {
            self.full = true;
            let _ = self.file.write_all(b"(the log is full: nothing more of this sitting is kept)\n");
            return;
        }
        if self.file.write_all(text.as_bytes()).is_ok() {
            self.written += text.len() as u64;
        }
    }
}

/// Begins the log for this window (`what` it opens on: "the start page", "a game"), where this run
/// keeps one, in a new file; the menu and the games played from it are one sitting, in one
/// program and one log. From here on standard error is copied into it.
pub fn begin(what: &str) {
    if LOG.get().is_some() || !wanted(|name| std::env::var(name).ok()) {
        return;
    }
    let now = crate::saves::now();
    let Some(path) = new_file(now) else { return };
    let Ok(file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) else { return };
    let written = file.metadata().map_or(0, |m| m.len());
    let Some((from, console)) = os::divert() else { return };
    let log = Log { path, out: Mutex::new(Out { file, written, full: false }), console, marks: Mutex::new((0, 0)), through: Condvar::new(), ended: false.into(), began: Instant::now() };
    if LOG.set(log).is_err() {
        return;
    }
    match std::thread::Builder::new().name("log".into()).spawn(move || copy(from)) {
        Ok(t) => {
            let _ = READER.set(t.thread().id());
        }
        Err(_) => {
            // (nothing would empty the pipe, and the program would stop when it was full)
            let log = LOG.get().unwrap();
            log.ended.store(true, std::sync::atomic::Ordering::Relaxed);
            log.console.restore();
            return;
        }
    }
    let (to, lines) = std::sync::mpsc::channel();
    if std::thread::Builder::new().name("log's lines".into()).spawn(move || write_notes(lines)).is_ok() {
        let _ = NOTES.set(to);
    }
    // a fault is in the log before the program goes
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        sync();
    }));
    let (day, _) = crate::note::day_and_time(now);
    let threads = std::thread::available_parallelism().map_or("?".to_string(), |n| n.to_string());
    let memory = os::memory().map_or(String::new(), |b| format!(", {} in use", bytes(b)));
    let command = crate::command_line().join(" ");
    let head = [
        format!("— {what}, process {}, began {day} {} UTC —", std::process::id(), clock(now)),
        crate::build_line(),
        format!("system: {} {}, {threads} threads{memory}", std::env::consts::OS, std::env::consts::ARCH),
        format!("command: {}", if command.is_empty() { "(none: the start page)" } else { &command }),
        format!("saved games: {}", crate::saves::folder().display()),
    ];
    let mut out = LOG.get().unwrap().out.lock().unwrap_or_else(|e| e.into_inner());
    out.put(&format!("\n{}\n", head.iter().map(|l| private(l)).collect::<Vec<_>>().join("\n")));
}

/// Whether this run keeps a log, given how to look up an environment variable.
fn wanted(var: impl Fn(&str) -> Option<String>) -> bool {
    match var("ISOSTATE_LOG").as_deref() {
        Some("off") => false,
        Some("on") => true,
        _ => var("ISOSTATE_SAVES").is_none_or(|v| v.is_empty()),
    }
}

/// A new log's file, named by the time `now` it begins, once the oldest are gone so that there
/// are `KEPT` with it.
fn new_file(now: u64) -> Option<PathBuf> {
    let dir = crate::saves::folder().join("logs");
    std::fs::create_dir_all(&dir).ok()?;
    let (day, _) = crate::note::day_and_time(now);
    let base = format!("{day} {}", clock(now).replace(':', ""));
    // (two begun in the same second: the second has a number)
    let path = (1..100).map(|n| dir.join(if n == 1 { format!("{base}.txt") } else { format!("{base} {n}.txt") })).find(|p| !p.exists())?;
    prune(&dir, KEPT - 1);
    Some(path)
}

/// Leaves the newest `keep` logs in `dir` and deletes the others: the files named as `new_file`
/// names them (a day first), oldest first by name, which is by when each began.
fn prune(dir: &Path, keep: usize) {
    let mut logs: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt") && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.len() > 10 && n.as_bytes()[..4].iter().all(u8::is_ascii_digit) && n.as_bytes()[4] == b'-'))
        .collect();
    logs.sort();
    for p in &logs[..logs.len().saturating_sub(keep)] {
        let _ = std::fs::remove_file(p);
    }
}

/// Copies what comes down standard error to where it went before, at once, and into the log, a line
/// at a time, until the program ends.
fn copy(mut from: std::fs::File) {
    let Some(log) = LOG.get() else { return };
    let mut buf = vec![0u8; 1 << 14];
    let mut line: Vec<u8> = Vec::new();
    // how much of `line` has gone on already
    let mut shown = 0;
    loop {
        let n = match from.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        let mut on = Vec::with_capacity(n);
        for &b in &buf[..n] {
            line.push(b);
            // (a line with no end for a long while is taken as it stands)
            if b == b'\n' || line.len() >= 1 << 16 {
                if line == MARK {
                    let mut m = log.marks.lock().unwrap_or_else(|e| e.into_inner());
                    m.1 += 1;
                    log.through.notify_all();
                } else {
                    on.extend_from_slice(&line[shown..]);
                    put_line(log, &plain(&line));
                }
                line.clear();
                shown = 0;
            }
        }
        // the start of a line not yet ended goes on at once (a progress line goes back over itself
        // and ends only when it is done), unless it may be a mark
        if !MARK.starts_with(&line) {
            on.extend_from_slice(&line[shown..]);
            shown = line.len();
        }
        log.console.write(&on);
    }
}

/// A line of standard error as the log keeps it: as the line last stood where it went back over
/// itself, with no colours or other control sequences, and no line end.
fn plain(line: &[u8]) -> String {
    let text = String::from_utf8_lossy(line);
    let text = text.trim_end_matches(['\n', '\r']);
    let text = text.rsplit('\r').next().unwrap_or("");
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // ESC [ ... up to a letter: a colour, most often
            if chars.next() == Some('[') {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
        } else if !c.is_control() || c == '\t' {
            out.push(c);
        }
    }
    out
}

/// Writes `text` into the log as a line, after the time of day.
fn put_line(log: &Log, text: &str) {
    if !text.trim().is_empty() {
        put_timed(log, &timed(text));
    }
}

/// `text` as a line of the log: the time of day before it, the player's folders by their variables.
fn timed(text: &str) -> String {
    format!("{} {}\n", clock(crate::saves::now()), private(text))
}

fn put_timed(log: &Log, line: &str) {
    log.out.lock().unwrap_or_else(|e| e.into_inner()).put(line);
}

/// Writes `text` into the log as a line of its own, not by way of standard error: the frames'
/// lines, which are for the log alone. The line is handed to a thread that writes it: the frame's
/// own thread says these, and must not stand while a slow disk takes them.
pub fn note(text: &str) {
    let Some(log) = LOG.get().filter(|l| !l.ended.load(std::sync::atomic::Ordering::Relaxed)) else { return };
    let line = timed(text);
    match NOTES.get() {
        Some(to) => {
            let _ = to.send(Note::Line(line));
        }
        None => put_timed(log, &line),
    }
}

/// The thread that writes `note`'s lines, in the order they were said.
fn write_notes(lines: std::sync::mpsc::Receiver<Note>) {
    let Some(log) = LOG.get() else { return };
    for n in lines {
        match n {
            Note::Line(line) => put_timed(log, &line),
            Note::Written(word) => {
                let _ = word.send(());
            }
        }
    }
}

/// Waits until `note`'s lines so far are in the log, for two seconds at the most.
fn notes_written() {
    if let Some(to) = NOTES.get() {
        let (word, written) = std::sync::mpsc::channel();
        if to.send(Note::Written(word)).is_ok() {
            let _ = written.recv_timeout(Duration::from_secs(2));
        }
    }
}

/// Waits until all that has been written to standard error is in the log, for two seconds at the
/// most: the lines written just before the program ends, or stops on a fault, would otherwise go
/// with the thread that copies them.
pub fn sync() {
    let Some(log) = LOG.get() else { return };
    if log.ended.load(std::sync::atomic::Ordering::Relaxed) || READER.get() == Some(&std::thread::current().id()) {
        return;
    }
    notes_written();
    let n = {
        let mut m = log.marks.lock().unwrap_or_else(|e| e.into_inner());
        m.0 += 1;
        m.0
    };
    let _ = std::io::stderr().lock().write_all(MARK);
    let until = Instant::now() + Duration::from_secs(2);
    let mut m = log.marks.lock().unwrap_or_else(|e| e.into_inner());
    while m.1 < n {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        m = log.through.wait_timeout(m, left).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// Ends the log of this window, with how it ended (`code`, the program's exit), and gives standard
/// error back as it was; `code` back, so that it can stand in `std::process::exit(end(1))`.
pub fn end(code: i32) -> i32 {
    let Some(log) = LOG.get() else { return code };
    if log.ended.load(std::sync::atomic::Ordering::Relaxed) {
        return code;
    }
    sync();
    let whole = METER.lock().unwrap_or_else(|e| e.into_inner()).take().map(|m| format!("; its frames: {}", m.all.said(m.began.elapsed())));
    note(&format!("the end, with {code}, after {}{}", length(log.began.elapsed()), whole.unwrap_or_default()));
    notes_written();
    log.ended.store(true, std::sync::atomic::Ordering::Relaxed);
    log.console.restore();
    code
}

/// Whether this run keeps a log (and a game's frames are to be counted for it).
pub fn kept() -> bool {
    LOG.get().is_some()
}

/// The log's file's name, "2026-12-16 102610.txt", where this run keeps one (a note says it:
/// note.rs).
pub fn file_name() -> Option<String> {
    LOG.get().and_then(|l| l.path.file_name()).map(|n| n.to_string_lossy().into_owned())
}

/// How the frames of the last ten seconds came, in a line, where a game's frames are counted: "the
/// last 10 seconds: 590 frames, 59.0 a second, median 9.3 ms, longest 31.0 ms" (a note says it).
pub fn lately() -> Option<String> {
    let meter = METER.lock().unwrap_or_else(|e| e.into_inner());
    let m = meter.as_ref()?;
    let (first, _) = *m.recent.front()?;
    let mut ms: Vec<f32> = m.recent.iter().map(|r| r.1).collect();
    ms.sort_by(f32::total_cmp);
    let took = m.last.map_or(Duration::ZERO, |l| l - first).as_secs_f32().max(1e-3);
    Some(format!("the last {:.0} seconds: {} frames, {:.1} a second, median {:.1} ms, longest {:.1} ms", took, ms.len(), ms.len() as f32 / took, ms[(ms.len() - 1) / 2], ms[ms.len() - 1]))
}

/// What a game's frame was, for the log's line a minute (main.rs `diagnose` fills it each frame;
/// the clock and the window are said only for the line, by `frame`'s `said`).
pub struct Sample {
    /// how long the pause before the frame was, held back by the pace (pace.rs `paused_ms`), in
    /// milliseconds: the frame's own time is the time since the frame before, less it
    pub paused_ms: f32,
    /// the rate the frame was held to, a second, or None for the screen's own
    pub held_to: Option<f64>,
    /// how far the camera stands from what it looks at
    pub camera: f32,
}

/// A spread of frames' own times: how many in each of a run of bins each 2 per cent wider than the
/// one before, from `LEAST_MS` up (to some 100 seconds), the longest, and how many were over
/// `STALL_MS`. What it says of them is so within 2 per cent, on a machine of any speed.
struct Spread {
    bins: Vec<u32>,
    n: u64,
    longest: f32,
    stalls: u32,
}

/// Where the first of `Spread`'s bins begins, in milliseconds, and how much wider each is than the
/// one before.
const LEAST_MS: f32 = 0.1;
const STEP: f32 = 1.02;

impl Spread {
    fn new() -> Spread {
        Spread { bins: vec![0; 700], n: 0, longest: 0.0, stalls: 0 }
    }

    fn add(&mut self, ms: f32) {
        let ms = ms.max(0.0);
        let last = self.bins.len() - 1;
        let bin = if ms <= LEAST_MS { 0 } else { ((ms / LEAST_MS).ln() / STEP.ln()) as usize };
        self.bins[bin.min(last)] += 1;
        self.n += 1;
        self.longest = self.longest.max(ms);
        self.stalls += (ms > STALL_MS) as u32;
    }

    /// The time under which `q` of the frames came, in milliseconds: the top of the bin it is in,
    /// or the longest, if that is less.
    fn at(&self, q: f64) -> f32 {
        let want = (q * self.n as f64).ceil().max(1.0) as u64;
        let mut seen = 0;
        for (i, &c) in self.bins.iter().enumerate() {
            seen += c as u64;
            if seen >= want {
                return (LEAST_MS * STEP.powi(i as i32 + 1)).min(self.longest);
            }
        }
        self.longest
    }

    /// "1714 frames, 28.6 a second | own time ms: median 9.3, 95% 14.2, 99% 31.0, longest 212,
    /// over 100: 2", over `took`.
    fn said(&self, took: Duration) -> String {
        if self.n == 0 {
            return "none".to_string();
        }
        let ms = |v: f32| if v < 100.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        format!(
            "{} frames, {:.1} a second | own time ms: median {}, 95% {}, 99% {}, longest {}, over {STALL_MS:.0}: {}",
            self.n,
            self.n as f64 / took.as_secs_f64().max(1e-3),
            ms(self.at(0.5)),
            ms(self.at(0.95)),
            ms(self.at(0.99)),
            ms(self.longest),
            self.stalls
        )
    }
}

/// The frames of a game's window, counted for its log.
struct Meter {
    began: Instant,
    last: Option<Instant>,
    minute_began: Instant,
    minute: Spread,
    /// how many of the minute's frames were held to each rate (None: the screen's own)
    held: Vec<(Option<u32>, u32)>,
    all: Spread,
    /// the frames of the last `LATELY`: when each ended, and its own time
    recent: std::collections::VecDeque<(Instant, f32)>,
}

/// Counts a game's frame, and writes the minute's line when a minute has gone by, with what `said`
/// says then of the clock (its date, and its speed or "stopped": "March 1784, Brisk") and of the
/// window (its size in pixels, full screen or not, and whether it is in front).
pub fn frame(s: Sample, said: impl FnOnce() -> (String, String)) {
    if !kept() {
        return;
    }
    let now = Instant::now();
    let mut meter = METER.lock().unwrap_or_else(|e| e.into_inner());
    let m = meter.get_or_insert_with(|| Meter { began: now, last: None, minute_began: now, minute: Spread::new(), held: Vec::new(), all: Spread::new(), recent: Default::default() });
    if let Some(last) = m.last {
        let own = (now - last).as_secs_f32() * 1000.0 - s.paused_ms;
        m.minute.add(own);
        m.all.add(own);
        m.recent.push_back((now, own.max(0.0)));
        while m.recent.front().is_some_and(|r| now - r.0 > LATELY) {
            m.recent.pop_front();
        }
        let rate = s.held_to.map(|r| r.round() as u32);
        match m.held.iter_mut().find(|h| h.0 == rate) {
            Some(h) => h.1 += 1,
            None => m.held.push((rate, 1)),
        }
    }
    m.last = Some(now);
    let took = now - m.minute_began;
    if took >= Duration::from_secs(60) {
        m.held.sort_by_key(|h| std::cmp::Reverse(h.1));
        let held: Vec<String> = m.held.iter().map(|(r, n)| format!("{n} held to {}", r.map_or("the screen".to_string(), |r| r.to_string()))).collect();
        let memory = os::memory().map_or(String::new(), |b| format!(" | memory {}", bytes(b)));
        let (clock, window) = said();
        let line = format!("frames, the last minute: {} ({}) | {clock} | camera {:.0} | {window}{memory}", m.minute.said(took), held.join(", "), s.camera);
        m.minute = Spread::new();
        m.held.clear();
        m.minute_began = now;
        drop(meter);
        note(&line);
    }
}

/// The time of day of `secs` (seconds since 1970), UTC: "10:22:31".
fn clock(secs: u64) -> String {
    let s = secs % 86_400;
    format!("{:02}:{:02}:{:02}", s / 3_600, s % 3_600 / 60, s % 60)
}

/// "3 h 12 min", "4 min 10 s", "12 s".
fn length(d: Duration) -> String {
    let s = d.as_secs();
    match s {
        0..60 => format!("{s} s"),
        60..3_600 => format!("{} min {} s", s / 60, s % 60),
        _ => format!("{} h {} min", s / 3_600, s % 3_600 / 60),
    }
}

/// "412 MB", "2.1 GB".
fn bytes(b: u64) -> String {
    if b >= 1 << 30 { format!("{:.1} GB", b as f64 / (1u64 << 30) as f64) } else { format!("{} MB", b >> 20) }
}

/// `text` with the player's own folders written as the variables that name them, so that the log
/// says `%APPDATA%\Isolated State` and not the folder with the player's name in it.
fn private(text: &str) -> String {
    private_with(text, |name| std::env::var(name).ok())
}

/// `private`, given how to look up an environment variable: the folders inside others first.
fn private_with(text: &str, var: impl Fn(&str) -> Option<String>) -> String {
    let mut text = text.to_string();
    for name in ["LOCALAPPDATA", "APPDATA", "USERPROFILE", "HOME"] {
        if let Some(dir) = var(name).filter(|d| d.len() > 3) {
            let put = if cfg!(windows) { format!("%{name}%") } else { format!("${name}") };
            text = text.replace(dir.as_str(), &put);
            // (and the same folder as the program itself often writes it, with forward slashes)
            text = text.replace(&dir.replace('\\', "/"), &put);
        }
    }
    text
}

#[cfg(unix)]
mod os {
    //! Standard error taken over on Linux and macOS: its file descriptor, 2, made the writing end of
    //! a pipe, and what it was kept as another.
    use std::fs::File;
    use std::io::Write;
    use std::os::fd::{AsRawFd, FromRawFd};

    unsafe extern "C" {
        fn pipe(fds: *mut i32) -> i32;
        fn dup(fd: i32) -> i32;
        fn dup2(from: i32, to: i32) -> i32;
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
        fn close(fd: i32) -> i32;
    }

    // (the same on Linux and macOS)
    const F_SETFD: i32 = 2;
    const FD_CLOEXEC: i32 = 1;

    /// Standard error as it was: none where it was closed.
    pub struct Console(Option<File>);

    /// The pipe's reading end, and standard error as it was, with the pipe in its place.
    pub fn divert() -> Option<(File, Console)> {
        let mut fds = [-1i32; 2];
        // SAFETY: plain calls on file descriptors this function made, or on 2; none is used again
        // where a call failed
        unsafe {
            if pipe(fds.as_mut_ptr()) != 0 {
                return None;
            }
            let was = dup(2);
            for fd in [fds[0], fds[1], was] {
                if fd >= 0 {
                    fcntl(fd, F_SETFD, FD_CLOEXEC);
                }
            }
            if dup2(fds[1], 2) < 0 {
                for fd in [fds[0], fds[1], was] {
                    if fd >= 0 {
                        close(fd);
                    }
                }
                return None;
            }
            close(fds[1]);
            Some((File::from_raw_fd(fds[0]), Console((was >= 0).then(|| File::from_raw_fd(was)))))
        }
    }

    impl Console {
        pub fn write(&self, bytes: &[u8]) {
            if let (Some(f), false) = (&self.0, bytes.is_empty()) {
                let _ = (&*f).write_all(bytes);
            }
        }

        /// Puts standard error back as it was, which closes the pipe's writing end.
        pub fn restore(&self) {
            // SAFETY: 2 is this program's standard error, and the descriptor kept is open
            unsafe {
                match &self.0 {
                    Some(f) => dup2(f.as_raw_fd(), 2),
                    None => close(2),
                };
            }
        }
    }

    /// How much memory the program holds (Linux: its resident set; macOS: not asked).
    pub fn memory() -> Option<u64> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let kb: u64 = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.trim().strip_suffix("kB")?.trim().parse().ok()?;
        Some(kb * 1024)
    }
}

#[cfg(windows)]
mod os {
    //! Standard error taken over on Windows: the process's standard error handle made the writing
    //! end of a pipe, which Rust's standard error asks for at each write, and what it was kept. A
    //! console is written to as a console, in UTF-16, so that what is not ASCII reads right.
    use std::fs::File;
    use std::io::Write;
    use std::os::windows::io::FromRawHandle;

    type Handle = *mut core::ffi::c_void;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;

    #[repr(C)]
    struct Counters {
        cb: u32,
        page_faults: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_non_paged: usize,
        quota_non_paged: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }

    // (back.rs `private_bytes` declares `K32GetProcessMemoryInfo` too: its counters are these, laid
    // out alike, PROCESS_MEMORY_COUNTERS_EX, or the build warns that the two clash)
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreatePipe(read: *mut Handle, write: *mut Handle, attributes: *const core::ffi::c_void, size: u32) -> i32;
        fn GetStdHandle(which: u32) -> Handle;
        fn SetStdHandle(which: u32, handle: Handle) -> i32;
        fn GetConsoleMode(handle: Handle, mode: *mut u32) -> i32;
        fn WriteConsoleW(handle: Handle, buffer: *const u16, n: u32, written: *mut u32, reserved: *const core::ffi::c_void) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn K32GetProcessMemoryInfo(process: Handle, counters: *mut Counters, cb: u32) -> i32;
    }

    /// Standard error as it was (0 where there was none, as in a program with no console), and
    /// whether it is a console.
    pub struct Console {
        was: usize,
        console: bool,
    }

    pub fn divert() -> Option<(File, Console)> {
        let (mut read, mut write): (Handle, Handle) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: the pipe's handles are this function's own (made so that the programs this one
        // starts are not handed them); the standard handle is only read, and then set to the pipe's
        unsafe {
            let was = GetStdHandle(STD_ERROR_HANDLE);
            let was = if was.is_null() || was as isize == -1 { 0 } else { was as usize };
            let mut mode = 0;
            let console = was != 0 && GetConsoleMode(was as Handle, &mut mode) != 0;
            if CreatePipe(&mut read, &mut write, std::ptr::null(), 1 << 16) == 0 {
                return None;
            }
            if SetStdHandle(STD_ERROR_HANDLE, write) == 0 {
                drop(File::from_raw_handle(read));
                drop(File::from_raw_handle(write));
                return None;
            }
            Some((File::from_raw_handle(read), Console { was, console }))
        }
    }

    impl Console {
        pub fn write(&self, bytes: &[u8]) {
            if self.was == 0 || bytes.is_empty() {
                return;
            }
            if self.console {
                let wide: Vec<u16> = String::from_utf8_lossy(bytes).encode_utf16().collect();
                for part in wide.chunks(8192) {
                    let mut done = 0;
                    // SAFETY: the console's handle, kept open, and a buffer of the length given
                    unsafe { WriteConsoleW(self.was as Handle, part.as_ptr(), part.len() as u32, &mut done, std::ptr::null()) };
                }
            } else {
                // (a file or a pipe, borrowed: it is not this program's to close)
                // SAFETY: the handle is open for as long as the program runs
                let mut f = std::mem::ManuallyDrop::new(unsafe { File::from_raw_handle(self.was as Handle) });
                let _ = f.write_all(bytes);
            }
        }

        pub fn restore(&self) {
            // SAFETY: setting the process's standard error back to the handle it had
            unsafe { SetStdHandle(STD_ERROR_HANDLE, self.was as Handle) };
        }

    }

    // (the handle is a number the process keeps; it is the same from every thread)
    unsafe impl Send for Console {}
    unsafe impl Sync for Console {}

    /// How much memory the program holds: its working set.
    pub fn memory() -> Option<u64> {
        let mut c: Counters = unsafe { std::mem::zeroed() };
        c.cb = std::mem::size_of::<Counters>() as u32;
        // SAFETY: the counters' own size is given, and the process is this one
        (unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) } != 0).then_some(c.working_set as u64)
    }

    /// How much memory the program has taken for itself (its private bytes), which the system
    /// does not trim as it may a working set.
    pub fn taken() -> Option<u64> {
        let mut c: Counters = unsafe { std::mem::zeroed() };
        c.cb = std::mem::size_of::<Counters>() as u32;
        // SAFETY: as in `memory`
        (unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) } != 0).then_some(c.pagefile as u64)
    }
}

/// A window as the log and a note say it: its size in pixels, and whether it is in a window or full
/// screen ("1200 by 860, in a window").
pub fn window_said(w: &bevy::window::Window) -> String {
    let how = if w.mode == bevy::window::WindowMode::Windowed { "in a window" } else { "full screen" };
    format!("{} by {}, {how}", w.physical_width(), w.physical_height())
}

/// How much memory the program holds, and has taken for itself (on Windows its private bytes;
/// elsewhere the same resident set), in bytes: for a scripted run's `memory` step (script.rs).
/// The bytes the program's own code holds, counted as they are asked for and given back: what
/// the system says the program has taken also holds the graphics driver's and what the heap keeps
/// for later, and this is only the program's (the script's `rounds` reads both).
pub fn in_use() -> u64 {
    IN_USE.load(std::sync::atomic::Ordering::Relaxed) as u64
}

static IN_USE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The bytes in use by the size of the pieces they were asked for in, by the power of two.
static BY_SIZE: [std::sync::atomic::AtomicUsize; 64] = [const { std::sync::atomic::AtomicUsize::new(0) }; 64];

fn by_size(size: usize, add: bool) {
    let b = &BY_SIZE[(usize::BITS - size.leading_zeros()) as usize % 64];
    if add {
        b.fetch_add(size, std::sync::atomic::Ordering::Relaxed);
    } else {
        b.fetch_sub(size, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the pieces of 1 to 8 MB are watched, where each was asked for (`watch_big`).
static WATCH_BIG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
type BigTable = std::collections::HashMap<usize, (usize, std::backtrace::Backtrace)>;
static BIG: Mutex<Option<BigTable>> = Mutex::new(None);
thread_local! {
    static IN_WATCH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Watch where each piece of 1 to 8 MB in use was asked for (a search for what the program
/// keeps that it should not; slow, and only when asked).
pub fn watch_big() {
    *BIG.lock().unwrap_or_else(|e| e.into_inner()) = Some(Default::default());
    WATCH_BIG.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn big_asked(ptr: *mut u8, size: usize) {
    if !(1 << 20..8 << 20).contains(&size) || !WATCH_BIG.load(std::sync::atomic::Ordering::Relaxed) || IN_WATCH.with(|w| w.replace(true)) {
        return;
    }
    let trace = std::backtrace::Backtrace::force_capture();
    if let Some(t) = BIG.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        t.insert(ptr as usize, (size, trace));
    }
    IN_WATCH.with(|w| w.set(false));
}

fn big_given_back(ptr: *mut u8, size: usize) {
    if !(1 << 20..8 << 20).contains(&size) || !WATCH_BIG.load(std::sync::atomic::Ordering::Relaxed) || IN_WATCH.with(|w| w.replace(true)) {
        return;
    }
    let gone = BIG.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|t| t.remove(&(ptr as usize)));
    drop(gone);
    IN_WATCH.with(|w| w.set(false));
}

/// The pieces of 1 to 8 MB in use, grouped by where they were asked for: the house's and the
/// crates' lines of each place, the most bytes first.
pub fn big_in_use() -> Vec<(usize, usize, String)> {
    IN_WATCH.with(|w| w.set(true));
    let mut by: std::collections::HashMap<String, (usize, usize)> = Default::default();
    if let Some(t) = BIG.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        for (size, trace) in t.values() {
            let text = trace.to_string();
            let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.starts_with("at ") && !l.contains("std::") && !l.contains("core::") && !l.contains("alloc::") && !l.contains("diagnostics::")).take(8).collect();
            let e = by.entry(lines.join(" < ")).or_default();
            e.0 += 1;
            e.1 += size;
        }
    }
    let mut v: Vec<(usize, usize, String)> = by.into_iter().map(|(k, (n, b))| (n, b, k)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    IN_WATCH.with(|w| w.set(false));
    v
}

/// The bytes in use in pieces of each size, by the power of two that bounds them.
pub fn in_use_by_size() -> Vec<(u32, u64)> {
    BY_SIZE.iter().enumerate().map(|(i, b)| (i as u32, b.load(std::sync::atomic::Ordering::Relaxed) as u64)).filter(|b| b.1 > 0).collect()
}

/// The system's allocator, counting (`in_use`): main.rs makes it the program's.
pub struct Counted;

// SAFETY: each call is the system allocator's own, with the same layout; the count beside it
// changes nothing of what is given
unsafe impl std::alloc::GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let p = unsafe { std::alloc::System.alloc(layout) };
        if !p.is_null() {
            IN_USE.fetch_add(layout.size(), std::sync::atomic::Ordering::Relaxed);
            by_size(layout.size(), true);
            big_asked(p, layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        let p = unsafe { std::alloc::System.alloc_zeroed(layout) };
        if !p.is_null() {
            IN_USE.fetch_add(layout.size(), std::sync::atomic::Ordering::Relaxed);
            by_size(layout.size(), true);
            big_asked(p, layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(ptr, layout) };
        IN_USE.fetch_sub(layout.size(), std::sync::atomic::Ordering::Relaxed);
        by_size(layout.size(), false);
        big_given_back(ptr, layout.size());
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { std::alloc::System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            IN_USE.fetch_add(new_size, std::sync::atomic::Ordering::Relaxed);
            IN_USE.fetch_sub(layout.size(), std::sync::atomic::Ordering::Relaxed);
            by_size(new_size, true);
            by_size(layout.size(), false);
            big_given_back(ptr, layout.size());
            big_asked(p, new_size);
        }
        p
    }
}

pub fn memory() -> (Option<u64>, Option<u64>) {
    #[cfg(windows)]
    return (os::memory(), os::taken());
    #[cfg(not(windows))]
    return (os::memory(), os::memory());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_kept_plain_as_it_last_stood() {
        assert_eq!(plain(b"\x1b[2m2026-12-16T10:22:31Z\x1b[0m \x1b[32m INFO\x1b[0m bevy_render: AdapterInfo\n"), "2026-12-16T10:22:31Z  INFO bevy_render: AdapterInfo");
        assert_eq!(plain(b"making the planet 20%\rmaking the planet 55%\rmaking the planet 100%\r\n"), "making the planet 100%");
        assert_eq!(plain(b"a line from Windows\r\n"), "a line from Windows");
    }

    #[test]
    fn the_players_folders_are_written_as_their_names() {
        let var = |name: &str| match name {
            "APPDATA" => Some(r"D:\people\someone\roaming".to_string()),
            "USERPROFILE" => Some(r"D:\people\someone".to_string()),
            _ => None,
        };
        let put = |name: &str| if cfg!(windows) { format!("%{name}%") } else { format!("${name}") };
        assert_eq!(private_with(r"kept at D:\people\someone\roaming\Isolated State\notes", var), format!(r"kept at {}\Isolated State\notes", put("APPDATA")));
        assert_eq!(private_with(r"loaded D:\people\someone\Desktop\game.json", var), format!(r"loaded {}\Desktop\game.json", put("USERPROFILE")));
        assert_eq!(private_with("kept at D:/people/someone/roaming/Isolated State/notes", var), format!("kept at {}/Isolated State/notes", put("APPDATA")));
    }

    #[test]
    fn a_log_is_kept_by_a_run_somebody_is_at_and_not_by_the_tests() {
        let with = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|p| p.0 == name).map(|p| p.1.to_string());
        assert!(wanted(with(&[])));
        assert!(!wanted(with(&[("ISOSTATE_SAVES", "/tmp/saves")])));
        assert!(wanted(with(&[("ISOSTATE_SAVES", "/tmp/saves"), ("ISOSTATE_LOG", "on")])));
        assert!(!wanted(with(&[("ISOSTATE_LOG", "off")])));
    }

    #[test]
    fn the_newest_twenty_are_kept() {
        let dir = crate::saves::test_dir("logs");
        std::fs::create_dir_all(&dir).unwrap();
        for d in 1..=25 {
            std::fs::write(dir.join(format!("2026-12-{d:02} 101500.txt")), "x").unwrap();
        }
        std::fs::write(dir.join("read me.txt"), "not a log").unwrap();
        prune(&dir, KEPT - 1);
        let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left.len(), KEPT);
        assert_eq!(left[0], "2026-12-07 101500.txt");
        assert!(left.contains(&"read me.txt".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_spread_says_its_median_and_its_stalls() {
        let mut s = Spread::new();
        for ms in [8.0, 9.0, 9.0, 10.0, 250.0, 400.0] {
            s.add(ms);
        }
        assert!((9.0..9.0 * STEP).contains(&s.at(0.5)), "{}", s.at(0.5));
        assert!((250.0..250.0 * STEP).contains(&s.at(0.8)), "{}", s.at(0.8));
        assert_eq!(s.longest, 400.0);
        assert_eq!(s.stalls, 2);
        assert_eq!(s.at(1.0), 400.0);
        // a slow machine's frames are told as they are, and not as the longest
        let mut slow = Spread::new();
        for ms in [1900.0, 1930.0, 1950.0, 5000.0] {
            slow.add(ms);
        }
        assert!((1930.0..1930.0 * STEP).contains(&slow.at(0.5)), "{}", slow.at(0.5));
    }
}
