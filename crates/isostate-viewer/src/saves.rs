//! Where saved games are kept, and how they are written so that a bad write
//! cannot lose one. What is in a save is the core's business
//! (`isostate_core::state_file`): the game as it stands, opened in the month
//! it was left.
//!
//! A game is kept as its planet's session (docs/designs/sandbox.md at v0.6.0, 6.8), in
//! a folder `sandbox` in a folder of the player's own: one session to a
//! planet, `sandbox/island-7.isosave`. It is saved at a year's end once two
//! minutes of the clock have passed since the last save, when the clock is
//! stopped after months played, after an edit by hand, and when the game is
//! left (`live::AUTOSAVE_EVERY`), on a thread of its own from a copy of the
//! game (`live::Keeper`). Beside it are the autosaves it replaced (`.1.isosave` the newest)
//! and, once a new game has been started on the same planet, the game before
//! it (`.previous.isosave`) and the few before that (`.previous.2.isosave`
//! and on). A file found in the session's place that cannot be read is set
//! aside as `.unread.isosave`. A plain start goes on with the session there.
//!
//! Four things keep a game somebody is playing from being lost:
//!
//! - Only play writes there. A start that nobody is at keeps nothing
//!   (`live::Opening::keeping`).
//! - One copy of the game at a time keeps a game in one place: a `Saver` holds
//!   a lock on `island-7.json.lock` for as long as it lives. The
//!   lock is the system's, on the open file, so a game that crashes lets go
//!   of it; the file itself stays, and means nothing with no game holding it.
//! - There is at every moment a latest save that is whole. A save is written
//!   under another name and renamed into place, and the game it replaces is
//!   copied aside before that, never moved.
//! - A file that says what no game could have written is not played
//!   (`Save::sound`), and a file that cannot be read is set aside, not
//!   written over.

use std::path::{Path, PathBuf};

use isostate_core::state_file::Head;

/// How many earlier years are kept beside the latest: two, so that the last
/// three autosaves are there. They are there to fall back on when the latest
/// cannot be read, and to go back a year or two after a mistake. Each save is
/// written whole and renamed into place, so only something outside the game
/// spoils one (a disk fault, a file opened in an editor and saved), and it
/// would have to spoil two running before the third was wanted. A save of a
/// colony in 1900 is near a hundred megabytes, so more would cost the disk
/// more than they give. As many files that could not be read are kept
/// (`unread`).
pub const KEPT: usize = 2;

/// How many earlier games on the same island are kept: three. Every game on
/// the island the game opens on by default shares one session, so this is
/// how many times a player can begin again there before the first game is
/// let go. A game is the whole island as it stands, near a hundred megabytes
/// in 1900, so the number is kept small (it was nine while a game was a log
/// of edits of a few hundred kilobytes).
/// Only a game somebody played takes a place: a game with no edits in it is
/// not set aside at all (`holds_orders`). A
/// place is also taken by a game's own save when it holds orders the game no
/// longer does (the rules changed and some could not be given again, or the
/// game was taken back some years and played another way): those orders are
/// in no other file.
pub const GAMES_KEPT: usize = 3;

/// The folder for saved games: `ISOSTATE_SAVES` if set; else the usual place
/// for a program's own files. The new economy keeps its own saves
/// apart from 0.6. A local folder is the fallback without a home directory.
/// In a test program the player's own place is never the answer (`folder_in_tests`).
pub fn folder() -> PathBuf {
    if let Some(dir) = ASIDE.get() {
        return dir.clone();
    }
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    #[cfg(test)]
    return folder_in_tests(var, &test_root());
    #[cfg(not(test))]
    folder_from(var)
}

/// `folder` in a test program: `ISOSTATE_SAVES` if set, else a folder of this program's own under
/// `root`, never the player's place, which this does not even look for. So a test that names no
/// folder, or that runs when nothing does, cannot reach the player's games. (The folder is the same
/// for the whole program and is not emptied: tests run side by side, and one may be using it.)
#[cfg(test)]
fn folder_in_tests(var: impl Fn(&str) -> Option<PathBuf>, root: &Path) -> PathBuf {
    var("ISOSTATE_SAVES").unwrap_or_else(|| root.join(format!("isostate-tests-{}", std::process::id())))
}

/// The folder a run nobody is at keeps what it writes in, where `ISOSTATE_SAVES` names none
/// (`aside`): set once, at the start of the program, before anything is written.
static ASIDE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The options that make a run one nobody is at: a script, pictures, a report of the land. Such a
/// run is a check, not the player's game.
const NOBODY_AT_IT: [&str; 9] = ["--script", "--view", "--shots", "--shot", "--land-shots", "--describe", "--class-map", "--page-shot", "--wilds"];

/// Where a run nobody is at keeps what it writes, where `ISOSTATE_SAVES` names no folder: its
/// saved games, its notes and its files of the window in `isostate-unattended`, and a planet it
/// must make in `isostate-globe` (the core's own, `globeland::cache_dir`), both in the system's
/// folder for temporary files. The player's own folder is not read or written by such a run, so
/// a helper that loses its `ISOSTATE_SAVES` cannot reach the player's games (21 December 2026: a
/// scripted run wrote a planet's lock and the start page's choices there). None for a run
/// somebody is at, or one whose folder is named. The planets go where `ISOSTATE_GLOBE_CACHE`
/// says, if it says.
pub fn aside(argv: &[String], var: impl Fn(&str) -> Option<PathBuf>, temp: &Path) -> Option<(PathBuf, PathBuf)> {
    if var("ISOSTATE_SAVES").is_some() || !argv.iter().any(|a| NOBODY_AT_IT.contains(&a.as_str())) {
        return None;
    }
    Some((temp.join("isostate-unattended"), var("ISOSTATE_GLOBE_CACHE").unwrap_or_else(|| temp.join("isostate-globe"))))
}

/// Keep this run's files in `dir` (`aside`). Called once, before anything is read or written.
pub fn keep_aside(dir: PathBuf) {
    let _ = ASIDE.set(dir);
}

/// Whether this run keeps its files aside (`aside`): its planets then go to the core's own folder,
/// never to one beside the saved games.
pub fn kept_aside() -> bool {
    ASIDE.get().is_some()
}

/// `folder` in the game itself, given how to look up an environment variable.
fn folder_from(var: impl Fn(&str) -> Option<PathBuf>) -> PathBuf {
    if let Some(dir) = var("ISOSTATE_SAVES") {
        return dir;
    }
    let home = if cfg!(windows) {
        var("APPDATA").map(|d| d.join("Isolated State"))
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|d| d.join("Library").join("Application Support").join("Isolated State"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|d| d.join(".local").join("share"))).map(|d| d.join("isolated-state"))
    };
    match home {
        Some(dir) => dir.join("matter-saves"),
        None => PathBuf::from("matter-saves"),
    }
}

/// Where the game on this planet is kept: its session, one to a planet, in
/// a folder of its own. What is kept beside it (its earlier years, the
/// sessions before it, a file that could not be read) is named by the
/// functions below.
pub fn session(seed: u64) -> PathBuf {
    session_in(&folder(), seed)
}

fn session_in(games: &Path, seed: u64) -> PathBuf {
    games.join("sandbox").join(format!("island-{seed}.{EXT}"))
}

/// The folder of saved games that a game on planet `seed` kept in `place` belongs to: `folder` for
/// the planet's session (`session`), and for a file named with `--save` the file's own, whatever
/// that folder is called.
pub fn folder_of(place: &Path, seed: u64) -> PathBuf {
    folder_among(place, seed, folder())
}

/// `folder_of`, given the folder of saved games.
fn folder_among(place: &Path, seed: u64, games: PathBuf) -> PathBuf {
    if place == session_in(&games, seed) { games } else { place.parent().unwrap_or(Path::new("")).to_path_buf() }
}

/// The ending of a saved game's file's name.
pub const EXT: &str = "isosave";

/// Where the notes typed at the window are kept (N; note.rs): a folder of
/// their own beside the sessions, one text and one picture a
/// note. Out of git wherever it is: `saves/` is in `.gitignore` for the case
/// with no per-user folder.
pub fn notes() -> PathBuf {
    folder().join("notes")
}

/// The file a copy of the game holds a lock on while it keeps a game in `path`.
pub fn lock_file(path: &Path) -> PathBuf {
    let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    path.with_file_name(format!("{name}.lock"))
}

/// `path` with a word before its extension: `a/b.json` and "1" give `a/b.1.json`.
fn beside(path: &Path, word: &str) -> PathBuf {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    path.with_file_name(format!("{stem}.{word}{ext}"))
}

/// The n-th save before the latest (1 is the newest).
pub fn earlier(path: &Path, n: usize) -> PathBuf {
    beside(path, &n.to_string())
}

/// The game that was on this island before a new one was started.
pub fn previous(path: &Path) -> PathBuf {
    beside(path, "previous")
}

/// The n-th game back that was on this island (1 is `previous`).
pub fn game_before(path: &Path, n: usize) -> PathBuf {
    if n <= 1 { previous(path) } else { beside(path, &format!("previous.{n}")) }
}

/// What was at the session's place and could not be read, set aside when
/// the game is first saved.
pub fn unread(path: &Path) -> PathBuf {
    beside(path, "unread")
}

/// The n-th such file back (1 is `unread`): a second file that cannot be read
/// does not take the place of the first.
pub fn unread_before(path: &Path, n: usize) -> PathBuf {
    if n <= 1 { unread(path) } else { beside(path, &format!("unread.{n}")) }
}

/// What the system said went wrong, as a clause: its own words, without the
/// full stop Windows puts in the middle ("Access is denied. (os error 5)"),
/// so that a refusal built on it is still one sentence.
pub fn plainly(e: &std::io::Error) -> String {
    e.to_string().replace(". (os error", " (os error")
}

/// A saved game's head (`state_file::Head`): what it is, without opening the
/// game. A file cut short is refused here.
pub fn read(path: &Path) -> Result<Head, String> {
    // (the system says of a folder only that access is denied)
    if path.is_dir() {
        return Err(format!("{}: not a saved game: it is a folder, and a saved game is a file in one", path.display()));
    }
    isostate_core::state_file::read_head(path).map(|(head, _)| head).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether a save holds anything of the player's: an edit carried out, or
/// one that waits. A game with none is its island's seed and a year, and the
/// seed makes it again, so it is not worth a place among the games kept.
pub fn holds_orders(save: &Head) -> bool {
    save.edits > 0
}

/// A save ready to be written: its head, the bytes of its file, and the
/// marks of its list of edits carried out as far as each
/// (`save::order_marks`), by which the save already in its place is known to
/// hold an edit this one does not (None: not known, and asked by the count of
/// edits and the date alone).
#[derive(Clone, Debug)]
pub struct Kept {
    pub head: Head,
    pub bytes: Vec<u8>,
    pub marks: Option<Vec<u64>>,
}

impl Kept {
    /// A file with a head and no game in it, for the tests of the saving.
    #[cfg(test)]
    pub fn bare(head: Head) -> Kept {
        let bytes = isostate_core::state_file::file_bytes(&head, None, &[]);
        Kept { head, bytes, marks: None }
    }

    /// Whether the save `old`, of the same game, holds an edit this one does
    /// not: its list of edits carried out is not where this one's begins (a
    /// game taken back to before an edit and given another), or more edits
    /// are in it, or it is later.
    pub fn short_of(&self, old: &Head) -> bool {
        let save = &self.head;
        let other_list = match (&self.marks, old.mark.is_empty()) {
            (Some(marks), false) => marks.get(old.orders).is_none_or(|&m| isostate_core::save::mark_words(m) != old.mark),
            _ => false,
        };
        old.edits > 0 && (other_list || save.edits < old.edits || (save.year, save.month) < (old.year, old.month))
    }
}

/// What `Saver::write` writes: a save ready to be written, or (in the tests)
/// something that makes one.
pub trait AsKept {
    fn kept(&self) -> std::borrow::Cow<'_, Kept>;
}

impl AsKept for Kept {
    fn kept(&self) -> std::borrow::Cow<'_, Kept> {
        std::borrow::Cow::Borrowed(self)
    }
}

#[cfg(test)]
impl AsKept for Head {
    fn kept(&self) -> std::borrow::Cow<'_, Kept> {
        std::borrow::Cow::Owned(Kept::bare(self.clone()))
    }
}

/// Whether a game may be kept at a place that was named (`--save`): nothing
/// is there, or a saved game is, and a file can be written beside it.
/// Anything else there is somebody's file (or a folder), and is not moved
/// aside or written over. Asked before a year is played, so that a place that
/// cannot be written is told at once and not after a century.
pub fn may_keep(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("--save needs the name of a file to save in".to_string());
    }
    if path.is_dir() {
        return Err(format!("{} is a folder, and --save needs the name of a file: name one inside it", path.display()));
    }
    if path.exists() {
        read(path).map_err(|e| format!("{e}, and --save writes only where nothing is or over a saved game it can read: name another file"))?;
    }
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let cannot = |e: std::io::Error| format!("a game cannot be kept in {}, because nothing can be written in {} ({}): name a file in a folder that can be written", path.display(), dir.display(), plainly(&e));
    std::fs::create_dir_all(dir).map_err(cannot)?;
    // a file of its own name, made and taken away again: not the name a save is written under
    let trying = beside(path, "trying");
    std::fs::OpenOptions::new().write(true).create_new(true).open(&trying).map_err(cannot)?;
    let _ = std::fs::remove_file(&trying);
    Ok(())
}

/// Why a place to keep a game in could not be taken.
#[derive(Debug, PartialEq)]
pub enum Held {
    /// another copy of the game is keeping a game there
    ByAnother,
    /// the lock's file could not be made, and why: nothing can be written there
    Unwritable(String),
}

/// What is written in a lock's file, for whoever opens it.
const LOCK_WORDS: &str = "A copy of Isolated State holds this file open while it keeps the game saved beside it,\nso that a second copy does not write over that game. The file stays when the game is\nclosed; it means nothing then, and may be deleted.\n";

/// The newest save that can be read: the latest, or failing that the
/// ones it replaced. With it, why any newer one was passed over. None if
/// there is no save at all.
pub fn read_latest(path: &Path) -> Option<(Head, PathBuf, Vec<String>)> {
    let mut passed = Vec::new();
    for n in 0..=KEPT {
        let p = if n == 0 { path.to_path_buf() } else { earlier(path, n) };
        if !p.exists() {
            continue;
        }
        match read(&p) {
            Ok(save) => return Some((save, p, passed)),
            Err(e) => passed.push(e),
        }
    }
    for e in &passed {
        eprintln!("a saved game could not be read: {e}");
    }
    None
}

/// What a write that is stopped in a test says: the next step never happened,
/// as when the program dies there.
const STOPPED: &str = "stopped, as a crash would stop it";

/// Copy a file whole: under another name first and then renamed, so that
/// the copy is at no moment half there.
fn copy_whole(from: &Path, to: &Path) -> std::io::Result<()> {
    let by = beside(to, "copying");
    // (opened for writing: Windows will not flush a file opened only to be read)
    let copied = std::fs::copy(from, &by).and_then(|_| std::fs::OpenOptions::new().write(true).open(&by)?.sync_all()).and_then(|()| std::fs::rename(&by, to));
    if copied.is_err() {
        let _ = std::fs::remove_file(&by);
    }
    copied
}

/// The files a write to `path` makes for a moment and renames (`Saver::write`, `copy_whole`): the
/// new save under its writing name, and the copies of the latest as the year before and as the
/// game before. A program stopped in the middle of a write, by a crash or by a script that cannot
/// go on, leaves one there; the next copy that takes the place clears them (`Saver::claim`).
fn left_half_done(path: &Path) -> [PathBuf; 3] {
    [beside(path, "writing"), beside(&earlier(path, 1), "copying"), beside(&previous(path), "copying")]
}

/// Writes one game's saves to one place.
pub struct Saver {
    pub path: PathBuf,
    /// what was there before has been looked at (and set aside, if it was another game)
    settled: bool,
    /// the lock's file, held open for as long as this lives (`claim`); it is
    /// only ever held, and let go when this is dropped
    _lock: Option<std::fs::File>,
    /// changes made to the folder by the write in hand, and (in a test) the
    /// one before which it is to stop
    steps: usize,
    stop_before: Option<usize>,
}

impl Saver {
    /// A saver that takes no lock: for a place nobody else can be writing
    /// (a test's own folder), or one whose folder cannot hold a lock.
    pub fn new(path: PathBuf) -> Saver {
        Saver { path, settled: false, _lock: None, steps: 0, stop_before: None }
    }

    /// Take the place for this copy of the game alone, or say that another
    /// copy has it. The lock is the system's, on a file held open beside the
    /// save: it goes when this is dropped and when the program ends, however
    /// it ends, so a game that crashed does not keep the next one out.
    pub fn claim(path: PathBuf) -> Result<Saver, Held> {
        let told = |e: std::io::Error| Held::Unwritable(format!("{}: {}", path.display(), plainly(&e)));
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(told)?;
        }
        let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock_file(&path)).map_err(told)?;
        match file.try_lock() {
            Ok(()) => {
                // (written under the lock; another copy cannot read it meanwhile, and need not)
                if file.metadata().is_ok_and(|m| m.len() == 0) {
                    use std::io::Write;
                    let _ = (&file).write_all(LOCK_WORDS.as_bytes());
                }
                // what a write stopped by a crash left half done: no other copy can be in the middle
                // of one while this holds the lock, and the save itself is whole either way
                for left in left_half_done(&path) {
                    let _ = std::fs::remove_file(left);
                }
                Ok(Saver { _lock: Some(file), ..Saver::new(path) })
            }
            Err(std::fs::TryLockError::WouldBlock) => Err(Held::ByAnother),
            // a folder that cannot hold a lock (some network drives): the game is kept there without one
            Err(std::fs::TryLockError::Error(e)) => {
                eprintln!("{} cannot be locked ({e}): keep to one copy of the game there", lock_file(&path).display());
                Ok(Saver::new(path))
            }
        }
    }

    /// Look at what is in the place again at the next write, as at the first:
    /// for a game taken back to before an edit (`Cmd::TakeBack`), whose next
    /// save holds fewer orders than the one there, which is set aside whole
    /// (`.previous.json`) and not written over. Once, at that write.
    pub fn look_again(&mut self) {
        self.settled = false;
    }

    /// Whether this copy holds the place's lock.
    #[cfg(test)]
    pub fn locked(&self) -> bool {
        self._lock.is_some()
    }

    /// Before a change to the folder. In a test a write can be told to stop
    /// here, and then leaves everything as a crash at that moment would.
    fn step(&mut self) -> Result<(), String> {
        self.steps += 1;
        if self.stop_before == Some(self.steps) { Err(STOPPED.to_string()) } else { Ok(()) }
    }

    /// Make room in the first of a row of files kept beside the save (the
    /// first, the second, and so on to `most`): each moves up a place, as far
    /// as the first gap, and with no gap the last is let go. Going only as far
    /// as a gap, a row that a crash left half moved is not moved onto itself.
    fn make_room(&mut self, name: &dyn Fn(usize) -> PathBuf, most: usize) -> Result<(), String> {
        let top = (1..=most).find(|&n| !name(n).exists()).unwrap_or(most);
        for n in (1..top).rev() {
            self.step()?;
            std::fs::rename(name(n), name(n + 1)).map_err(|e| format!("{}: {e}", self.path.display()))?;
        }
        Ok(())
    }

    /// Write the save in place of the latest. At a year's end the latest is
    /// first kept as an earlier one, so the last few years can be gone back to.
    ///
    /// The new file is written whole under another name and then renamed, so
    /// the latest is at every moment either the old one or the new one.
    pub fn write(&mut self, save: &impl AsKept, year_end: bool) -> Result<(), String> {
        let save = save.kept();
        let save = save.as_ref();
        let path = self.path.clone();
        // a folder of that name would be renamed like a file, with all that is in it
        if path.as_os_str().is_empty() || path.is_dir() {
            return Err(format!("{}: that is not the name of a file", path.display()));
        }
        let tmp = beside(&path, "writing");
        self.steps = 0;
        let written = self.write_by_way_of(&path, &tmp, save, year_end);
        if written.as_ref().is_err_and(|e| e != STOPPED) {
            // nothing half-written is left lying beside the save
            let _ = std::fs::remove_file(&tmp);
        }
        written
    }

    fn write_by_way_of(&mut self, path: &Path, tmp: &Path, kept: &Kept, year_end: bool) -> Result<(), String> {
        let save = &kept.head;
        let told = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(told)?;
        }
        self.step()?;
        {
            use std::io::Write;
            let mut f = std::fs::File::create(tmp).map_err(told)?;
            f.write_all(&kept.bytes).map_err(told)?;
            // on the disk before it takes the latest's place
            f.sync_all().map_err(told)?;
        }
        // the latest is another game's: its years are not this game's to keep
        let mut others = false;
        if !self.settled {
            // the game that is here, and the file it is in: the latest, or if
            // that cannot be read the newest of the years kept beside it that
            // can, which is the one a player was offered to go on with
            let here = match read(path) {
                Ok(old) => Some((old, path.to_path_buf())),
                Err(_) => {
                    // a file that cannot be read (a save cut short, one written by
                    // a later version of the game, or one that says what no game
                    // could): it is set aside, where the years to come cannot
                    // push it out, and behind it the few set aside before
                    if path.exists() {
                        self.make_room(&|n| unread_before(path, n), KEPT)?;
                        self.step()?;
                        std::fs::rename(path, unread(path)).map_err(told)?;
                    }
                    (1..=KEPT).find_map(|n| read(&earlier(path, n)).ok().map(|old| (old, earlier(path, n))))
                }
            };
            // another game's save is here (a new game on the same island, or
            // a file named with --save): it is set aside whole, not written
            // over, and so are those set aside before it, so that starting a
            // new game by mistake does not lose the one that mattered. It is
            // copied aside and stays where it is until the new save takes its
            // place, so there is no moment with no latest save.
            if let Some((old, file)) = here {
                others = old.started != save.started || old.planet != save.planet;
                // The same game, but the save that is here holds edits this one
                // does not, or is later than it: the game was taken back to before
                // an edit, or some years, and played another way. That game is in no
                // other file, so it is set aside like another game's. (A game played
                // on only ever adds to its edits, so its list begins with the last's.)
                let fuller = !others && kept.short_of(&old);
                // (a game with nothing of the player's in it takes no place among
                // those kept, and one set aside already by a write that then
                // failed is not set aside twice)
                if (others || fuller) && holds_orders(&old) && read(&previous(path)).ok().as_ref() != Some(&old) {
                    self.make_room(&|n| game_before(path, n), GAMES_KEPT)?;
                    self.step()?;
                    copy_whole(&file, &previous(path)).map_err(told)?;
                }
                // another game's earlier saves are years the one set aside already
                // holds (and of a game with no orders, years the seed makes again):
                // the new game's years are not to push another game's out one by
                // one. The oldest goes first: a write that dies among them leaves
                // the newest, which is the one set aside, to be known again
                for n in (1..=KEPT).rev().filter(|_| others) {
                    if earlier(path, n).exists() {
                        self.step()?;
                        let _ = std::fs::remove_file(earlier(path, n));
                    }
                }
            }
        }
        // (a latest that the newest earlier save already is was kept by a write
        // that then failed: it is not kept a second time, pushing an older year out)
        let kept_already = || read(path).is_ok_and(|latest| read(&earlier(path, 1)).is_ok_and(|one| one == latest));
        if year_end && !others && path.exists() && !kept_already() {
            self.make_room(&|n| earlier(path, n), KEPT)?;
            // copied, not moved: there is no moment without a latest
            self.step()?;
            copy_whole(path, &earlier(path, 1)).map_err(told)?;
        }
        self.step()?;
        std::fs::rename(tmp, path).map_err(told)?;
        // what was there has been dealt with once the new save is in its place, and not before:
        // a write that failed on the way looks again
        self.settled = true;
        Ok(())
    }
}

/// Seconds since 1970.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The arguments to start this program again on a new game on the island
/// being played (Begin again): the ones it was started with, less the save it
/// was told to load and the years it was told to play first, and with the
/// island of the game on the table (a save that was loaded may be of another
/// island than the one the arguments name). The last year that was asked for
/// (`--to`) is kept, so the new game runs to it; with none asked for it runs
/// to 2050, as every new game does. The start is the button's (`start`, by its
/// word: docs/rules/landfall.md), the one the game on the table began from:
/// `--landfall` or `--settled` for those, and nothing for the game's own,
/// half settled. The start's two switches go with the start, so `--settlers`
/// and `--ideas-by-sea` are left out too, and so are the island's settings
/// (`--island`): a new game is the island as it comes.
pub fn new_game_args(args: &[String], seed: u64, start: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            // (a script is of the game that was on the table, not of the new one)
            "--load" | "--seed" | "--advance" | "--script" => i += 1,
            // (the start's switches go with the start, which is the button's; and the island's
            // settings with the island, which the start page chooses)
            "--settlers" | "--ideas-by-sea" | "--island" => i += 1,
            "--new" | "--sandbox" => {}
            // (the start is the button's: landfall, docs/rules/landfall.md, or the game's own)
            "--landfall" | "--settled" => {}
            a => out.push(a.to_string()),
        }
        i += 1;
    }
    out.extend(["--seed".to_string(), seed.to_string(), "--new".to_string()]);
    match start {
        "landfall" => out.push("--landfall".to_string()),
        "settled" => out.push("--settled".to_string()),
        _ => {}
    }
    out
}

/// What a game's start's two switches say of it, where they are not the
/// start's own (docs/rules/landfall.md, "The start's switches"): "no settlers"
/// and "no technology from abroad" for a colony alone; on the settled island,
/// "settlers by ship" and "technology from abroad". Nothing for a start as it
/// comes. The start page's list of saved games, the card of a game gone on
/// with and the run's own lines say these.
pub fn switch_words(s: isostate_core::save::Switches) -> Vec<&'static str> {
    let mut v = Vec::new();
    match s.settlers {
        Some(true) => v.push("settlers by ship"),
        Some(false) => v.push("no settlers"),
        None => {}
    }
    match s.ideas_by_sea {
        Some(true) => v.push("technology from abroad"),
        Some(false) => v.push("no technology from abroad"),
        None => {}
    }
    // (the rules, not the start: docs/designs/experimental.md at v0.6.0)
    if s.experimental {
        v.push("experimental rules");
    }
    v
}

/// Why a game is not gone on with (`Listed::refused`), as a sentence of the
/// page's: its first letter a capital, and a full stop.
pub fn sentence(why: &str) -> String {
    let mut c = why.chars();
    c.next().map(|first| format!("{}{}.", first.to_uppercase(), c.as_str())).unwrap_or_default()
}

/// What an island's settings say of a game, where they are not the usual
/// island's (isostate_core::island): "rain 600 mm/yr", "coal ×2", "population
/// 270,000", in the order of the settings, with the start page's own labels
/// and numbers. Nothing for the usual island. The start page's list of saved
/// games and the card of a game gone on with say these.
///
/// The people of 1750 are set as the island settled whole has them (`pop0`): a half-settled game
/// keeps those of its half's towns (`landfall::halve`), so its card says the figure is the whole
/// island's. `start` is the game's start by its word (`start_word`).
pub fn island_words(island: &isostate_core::island::Island, start: &str) -> Vec<String> {
    // (the globe's knobs by their names, then the island's settings)
    let knobs = isostate_core::globeland::KNOBS.iter().filter_map(|k| island.knobs.get(k.key).map(|v| format!("{} {v}", k.name.to_lowercase())));
    let whole = |i: usize| if start == "half" && isostate_core::island::SETTINGS[i].name == "people" { " settled whole" } else { "" };
    knobs
        .chain((0..isostate_core::island::SETTINGS.len()).filter_map(|i| island.get(i).map(|v| format!("{} {}{}", SETTING_LABELS.get(i).copied().unwrap_or(isostate_core::island::SETTINGS[i].name), setting_words(i, v), whole(i)))))
        .collect()
}

/// A start by the word a save keeps (`landfall::STARTS`), as a word of the program's own: a save
/// that names none, or one this version does not know, began on the settled island, as every game
/// did until 20 December 2026.
pub fn start_word(saved: &str) -> &'static str {
    isostate_core::landfall::STARTS.iter().copied().find(|w| *w == saved).unwrap_or("settled")
}

/// A start's name on a card: Half settled, Settled or Landfall (the start page's names).
pub fn start_name(start: &str) -> &'static str {
    match start {
        "half" => "Half settled",
        "landfall" => "Landfall",
        _ => "Settled",
    }
}

/// The island's settings by the names the start page gave them while it offered them (until 20
/// December 2026), in the order of `isostate_core::island::SETTINGS`: a game made with them says them so.
const SETTING_LABELS: [&str; 8] = ["coal", "ore", "stone", "clay", "woodland", "population", "market towns", "old country"];

/// A setting's value as the page showed it: "×1.5", "135,000", "6".
fn setting_words(i: usize, v: f64) -> String {
    match isostate_core::island::SETTINGS[i].unit {
        "m" => format!("{} m", crate::ui::thousands(v as f32)),
        "mm a year" => format!("{} mm/yr", crate::ui::thousands(v as f32)),
        "times" => format!("\u{00d7}{v}"),
        // the old country by the term the new game's card gave it, where it is one of its stops
        // (21 December 2026: the welcome card said "9 a km²" where the card had said Thin)
        "a km2" => match crate::start_page::OLD_COUNTRY.iter().find(|(_, d)| (d - v).abs() < 0.01) {
            Some((term, _)) => term.to_string(),
            None => format!("{v:.0} a km\u{00b2}"),
        },
        _ => crate::ui::thousands(v as f32),
    }
}

// ------------------------------------------------------------------ the saved games, listed

/// A saved game as the start page lists it (start_page.rs): where it is,
/// what it is, and when it was last written.
#[derive(Clone, Debug)]
pub struct Listed {
    pub path: PathBuf,
    /// Whether replacing this save sets a copy aside (the same rule as Saver).
    pub has_orders: bool,
    pub seed: u64,
    /// the last year played, and the months of the next one played after it
    pub year: i64,
    pub month: usize,
    /// the year it is played to
    pub to: i64,
    /// why this version does not go on with it, if it does not: it stood on a land the game
    /// no longer makes (`Save::refused`: a save of 0.2 or before). The start page lists it
    /// still, says so on its row, and does not start it
    pub refused: Option<&'static str>,
    /// the start it was begun from, by its word (`start_word`: "half", "settled" or "landfall";
    /// docs/rules/landfall.md)
    pub start: &'static str,
    /// the start's two switches, where it was begun with either otherwise than its start has them
    pub switches: isostate_core::save::Switches,
    /// the island's settings, where any is not the usual island's (`Save::island`)
    pub island: isostate_core::island::Island,
    /// when the file was last written, in seconds since 1970
    pub when: u64,
    /// when its game began (`Save::started`), by which its name is kept (`names`)
    pub started: u64,
    /// its name: the one the player gave it, or its own (`save_name`)
    pub name: String,
    /// the version that saved it, where its planet is one this version makes anew
    /// (`Save::planet_anew`: a save of 0.4); None otherwise
    pub anew: Option<String>,
    /// the planet it is played again on, its number and the globe's knobs as the game reads
    /// them (`Save::params`), where it stands on a piece of a globe: what the start page asks
    /// of it to know whether going on first makes the planet (`unmade`)
    pub planet: Option<(u64, isostate_core::globeland::GlobeParams)>,
    /// people on the island when it was saved
    pub people: u64,
    /// the small picture taken of the window when it was saved, a PNG (none
    /// for a game saved with no window)
    pub picture: Option<std::sync::Arc<Vec<u8>>>,
    /// a copy kept of a saved game (`copy_save`), not a planet's session
    pub copy: bool,
}

impl Listed {
    /// Whether going on with it makes its planet first, a minute or more: its region is not
    /// kept beside the saves, nor carried by the release (`globeland::cached`). (A planet in
    /// the page's hand is not the game's: the game is another program, and reads the disk.)
    pub fn unmade(&self) -> bool {
        self.planet.as_ref().is_some_and(|(seed, g)| !isostate_core::globeland::cached(*seed, g))
    }

    /// The arguments that go on with it, as the start page runs them: gone on
    /// with by name and kept where it is, as a plain start keeps it (`--load`
    /// keeps a session in its session, which is where it was read from).
    pub fn args(&self) -> Vec<String> {
        vec!["--load".into(), self.path.to_string_lossy().into_owned()]
    }
}

/// The planet in a session's own name, `island-7.isosave`; None for any other
/// name, among them the earlier years and the games set aside beside it
/// (`island-7.1.json`), and the names of the development builds before 0.7.0
/// (`island-7.json`), whose games are not played.
pub fn named_for(name: &str) -> Option<u64> {
    let seed = name.strip_prefix("island-")?.strip_suffix(".isosave")?;
    // (digits only: "7", never "7.previous")
    (!seed.is_empty() && seed.bytes().all(|b| b.is_ascii_digit())).then(|| seed.parse().ok()).flatten()
}

/// Every saved game in `folder` that a plain start or the start page would
/// go on with, the newest first: each planet's session. The earlier years
/// kept beside each and the games set aside are not listed (they are there
/// to fall back on, and `--load` opens any of them). A file that cannot be
/// read is passed over with a line on standard error. Reading is quick: only
/// each file's head and picture are read, and nothing is opened.
pub fn listed_in(folder: &Path) -> Vec<Listed> {
    let mut out = Vec::new();
    let names = names_in(folder);
    // each planet's session, and the copies kept of saved games (`copy_save`), each by its own name
    let sessions = std::fs::read_dir(folder.join("sandbox")).into_iter().flatten().flatten().filter(|e| named_for(&e.file_name().to_string_lossy()).is_some());
    // (a copy cut short by a crash, `NAME.copying.isosave`, is not a game: `copy_whole`, `keep_copy`)
    let copies = std::fs::read_dir(folder.join(COPIES)).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == EXT) && !e.path().file_stem().is_some_and(|s| s.to_string_lossy().ends_with(".copying")));
    for (entry, copy) in sessions.map(|e| (e, false)).chain(copies.map(|e| (e, true))) {
        let path = entry.path();
        let when = entry.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        match isostate_core::state_file::read_head(&path) {
            Ok((s, picture)) => out.push(Listed {
                has_orders: holds_orders(&s),
                seed: s.planet,
                year: s.year,
                month: s.month,
                to: s.to,
                refused: None,
                start: start_word(&s.start),
                switches: s.switches(),
                island: s.settings.clone(),
                when,
                started: s.started,
                name: if copy {
                    path.file_stem().map_or_else(|| s.name.clone(), |n| n.to_string_lossy().into_owned())
                } else {
                    save_name(names.iter().find(|(at, _)| *at == s.started).map(|(_, n)| n.as_str()), s.planet)
                },
                anew: None,
                planet: isostate_core::save::head_params(&s).ok().map(|p| (p.seed, p.land.globe)),
                people: s.people,
                picture: picture.map(std::sync::Arc::new),
                copy,
                path,
            }),
            Err(e) => eprintln!("the start page passes over a saved game it cannot read: {e}"),
        }
    }
    out.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.path.cmp(&b.path)));
    out
}

/// The folder beside the sessions where copies of saved games are kept.
pub const COPIES: &str = "copies";

/// Keep a copy of a saved game, under its name and date, in the folder of
/// copies (`COPIES`), where the Load page lists it: a game to go back to
/// whatever is played after. Going on with a copy goes on with it in its
/// planet's session, as going on with any save does. Says where it went.
pub fn copy_save(folder: &Path, s: &Listed) -> Result<PathBuf, String> {
    let dir = folder.join(COPIES);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), plainly(&e)))?;
    // (a name a file may have on every system: letters, digits, spaces and a few marks)
    let plain: String = format!("{} {}", s.name, if s.month == 0 { (s.year + 1).to_string() } else { format!("{}-{:02}", s.year + 1, s.month + 1) })
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_()".contains(c) { c } else { '-' })
        .collect();
    let mut to = dir.join(format!("{}.{EXT}", plain.trim()));
    for n in 2.. {
        if !to.exists() {
            break;
        }
        to = dir.join(format!("{} ({n}).{EXT}", plain.trim()));
    }
    copy_whole(&s.path, &to).map_err(|e| format!("{}: {}", to.display(), plainly(&e)))?;
    Ok(to)
}

/// Keep a save ready to be written in the folder of copies (`COPIES`) under `name`, where the Load
/// page lists it by that name: the game as it stood before a take back over more than a year
/// (take_back.rs). A name taken already gets " (2)" and on. Written whole under another name and
/// renamed into place, as a save is. Says the name it went under.
pub fn keep_copy(folder: &Path, name: &str, kept: &Kept) -> Result<String, String> {
    let dir = folder.join(COPIES);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), plainly(&e)))?;
    // (a name a file may have on every system: letters, digits, spaces and a few marks)
    let plain: String = name.chars().map(|c| if c.is_alphanumeric() || " -_(),".contains(c) { c } else { '-' }).collect();
    let plain = plain.trim().to_string();
    let mut named = plain.clone();
    for n in 2.. {
        if !dir.join(format!("{named}.{EXT}")).exists() {
            break;
        }
        named = format!("{plain} ({n})");
    }
    let to = dir.join(format!("{named}.{EXT}"));
    let by = beside(&to, "copying");
    let written = (|| {
        use std::io::Write;
        let mut f = std::fs::File::create(&by)?;
        f.write_all(&kept.bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&by, &to)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&by);
        return Err(format!("{}: {}", to.display(), plainly(&e)));
    }
    Ok(named)
}

/// Delete a saved game from the Load page: a copy, or a planet's session
/// with the autosaves kept beside it (the games set aside before it stay,
/// for `--load`). It cannot be had back.
pub fn delete_save(s: &Listed) -> Result<(), String> {
    let gone = |p: &Path| match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {}", p.display(), plainly(&e))),
        _ => Ok(()),
    };
    if !s.copy {
        for n in (1..=KEPT).rev() {
            gone(&earlier(&s.path, n))?;
        }
    }
    gone(&s.path)
}

/// The names the player has given saved games (Lexi 107: "The ability to rename saves"), in a
/// file of their own beside the saves, `names.txt`: a line to a game, when it began
/// (`Save::started`), a tab and the name. A game is known by when it began, not by its file, so
/// a new game on the same island, which takes the file's place, is not given the old one's name,
/// and a game set aside keeps its own. What is in a save is the core's, and stays as it was. A
/// game with no line has its own name (`save_name`).
pub fn names_in(folder: &Path) -> Vec<(u64, String)> {
    lines_in(folder, NAMES)
}

/// The lines of the file kept beside the saves by when each game began (`names_in`): when, a
/// tab, and what.
fn lines_in(folder: &Path, file: &str) -> Vec<(u64, String)> {
    let Ok(text) = std::fs::read_to_string(folder.join(file)) else { return Vec::new() };
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).filter_map(|(at, v)| Some((at.trim().parse().ok()?, v.trim().to_string()))).filter(|(_, v)| !v.is_empty()).collect()
}

/// Put a game's line in that file, or with nothing let it go; written whole under
/// another name and renamed into place, as a save is.
fn set_line(folder: &Path, file: &str, head: &str, started: u64, value: &str) -> std::io::Result<()> {
    let mut lines: Vec<(u64, String)> = lines_in(folder, file).into_iter().filter(|(at, _)| *at != started).collect();
    if !value.is_empty() {
        lines.push((started, value.to_string()));
    }
    std::fs::create_dir_all(folder)?;
    let mut text = format!("# {head}\n");
    for (at, v) in &lines {
        text.push_str(&format!("{at}\t{v}\n"));
    }
    let tmp = folder.join(format!("{file}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, folder.join(file))
}

/// The file the names are kept in, in the saves' folder.
pub const NAMES: &str = "names.txt";

/// The longest name a saved game may have, in letters.
pub const NAME_LONGEST: usize = 40;

/// The name given to the game that began at `started`, if any.
pub fn name_given(folder: &Path, started: u64) -> Option<String> {
    names_in(folder).into_iter().find(|(at, _)| *at == started).map(|(_, n)| n)
}

/// Give the game that began at `started` a name, or with an empty one let it have its own again.
/// The file is written whole under another name and renamed into place, as a save is.
pub fn set_name(folder: &Path, started: u64, name: &str) -> std::io::Result<()> {
    let name: String = name.chars().filter(|c| !c.is_control()).take(NAME_LONGEST).collect::<String>().trim().to_string();
    set_line(folder, NAMES, "The names given to saved games: when each game began, a tab, and its name.", started, &name)
}

/// A saved game's name: the one given, or its planet's, "Planet 7".
pub fn save_name(given: Option<&str>, seed: u64) -> String {
    match given {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => crate::ui::island_name(seed),
    }
}

/// Where the tests keep their folders: `ISOSTATE_TEST_DIR` if that is set
/// (so that a helper's runs stay where it was told to keep them), else the
/// system's folder for temporary files.
#[cfg(test)]
fn test_root() -> PathBuf {
    std::env::var_os("ISOSTATE_TEST_DIR").filter(|v| !v.is_empty()).map_or_else(std::env::temp_dir, PathBuf::from)
}

/// `ISOSTATE_SAVES` as one test has it: named, or absent, from the making of this until it is
/// dropped, at the test's end or in its panic; then it is as it was found, so that the folder the
/// runner named holds for the rest of the program.
///
/// The variable is the whole program's and tests run on several threads, so the tests that set it
/// take turns: this holds `TURN` for as long as it lives, and nothing else in the tests writes the
/// variable. A test beside it that only reads the folder may be told this one's for a while; it
/// is a test's folder all the same. (Setting a variable while another thread reads one is safe on
/// Windows; elsewhere it is so for readers that go through `std::env`, as all of ours do.)
#[cfg(test)]
pub struct SavesNamed {
    found: Option<std::ffi::OsString>,
    _turn: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl SavesNamed {
    /// `ISOSTATE_SAVES` names `dir`, or with None is absent.
    pub fn new(dir: Option<&Path>) -> SavesNamed {
        static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        // (a test that failed while holding it has let it go all the same)
        let turn = TURN.lock().unwrap_or_else(|held| held.into_inner());
        let named = SavesNamed { found: std::env::var_os("ISOSTATE_SAVES"), _turn: turn };
        put_saves(dir.map(Path::as_os_str));
        named
    }
}

#[cfg(test)]
impl Drop for SavesNamed {
    fn drop(&mut self) {
        // (before the turn is let go: a struct's fields are dropped after this)
        put_saves(self.found.as_deref());
    }
}

/// Set or remove `ISOSTATE_SAVES`: for `SavesNamed` alone, which says why it is safe.
#[cfg(test)]
fn put_saves(to: Option<&std::ffi::OsStr>) {
    match to {
        Some(dir) => unsafe { std::env::set_var("ISOSTATE_SAVES", dir) },
        None => unsafe { std::env::remove_var("ISOSTATE_SAVES") },
    }
}

/// A folder of a test's own, empty, under `test_root`.
#[cfg(test)]
pub fn test_dir(name: &str) -> PathBuf {
    let dir = test_root().join(format!("isostate-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// How long a test waits for something that takes a moment (another copy to
/// let go of its place, the simulation's thread to write a save): `secs`, which
/// is many times what a quiet machine needs, times `ISOSTATE_TEST_PATIENCE` if
/// that is set (2 doubles every wait). A test waits for the thing itself and
/// goes on the moment it is there; the limit is only so that a test which
/// would otherwise wait for ever stops.
#[cfg(test)]
pub fn patience(secs: f32) -> std::time::Duration {
    let times = std::env::var("ISOSTATE_TEST_PATIENCE").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|t| t.is_finite() && *t > 0.0).unwrap_or(1.0);
    std::time::Duration::from_secs_f32(secs * times)
}

/// Look every millisecond or so until `there` is true, for as long as
/// `patience(secs)`: false if it never was.
#[cfg(test)]
pub fn waited_for(secs: f32, mut there: impl FnMut() -> bool) -> bool {
    let (t0, limit) = (std::time::Instant::now(), patience(secs));
    loop {
        if there() {
            return true;
        }
        if t0.elapsed() > limit {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// What a test says when a wait ran out: that it gave up waiting, which is
/// not the same as having seen a wrong answer.
#[cfg(test)]
pub fn gave_up(secs: f32, what: &str) -> String {
    format!(
        "timed out after {:.0} s waiting: {what}. No wrong answer was seen; a machine busy enough can run a wait out, and ISOSTATE_TEST_PATIENCE=3 waits three times as long",
        patience(secs).as_secs_f32()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::save::{Given, Order};

    /// A save as these tests write it: whose game, when, and the edits in
    /// it. Its head says the edits by their number, and by their words in
    /// its check, so that two saves with other edits are two heads.
    #[derive(Clone, Debug, PartialEq)]
    struct Save {
        started: u64,
        year: i64,
        month: usize,
        seed: u64,
        orders: Vec<Given>,
        waiting: Vec<Order>,
        /// bytes of picture, for a file big enough to take a while to write
        pad: usize,
    }

    impl Save {
        fn head(&self) -> Head {
            Head {
                version: "0.1.0".into(),
                name: format!("game {}", self.started),
                planet: self.seed,
                started: self.started,
                year: self.year,
                month: self.month,
                to: 1900,
                edits: self.orders.len() + self.waiting.len(),
                orders: self.orders.len(),
                mark: isostate_core::save::mark_words(*isostate_core::save::order_marks(&self.orders).last().unwrap()),
                check: format!("{:?}{:?}", self.orders, self.waiting),
                land_model: 3,
                start: "settled".into(),
                ..Default::default()
            }
        }

        /// The file's bytes.
        fn bytes(&self) -> Vec<u8> {
            isostate_core::state_file::file_bytes(&self.head(), (self.pad > 0).then(|| vec![7u8; self.pad]).as_deref(), &[])
        }
    }

    impl AsKept for Save {
        fn kept(&self) -> std::borrow::Cow<'_, Kept> {
            std::borrow::Cow::Owned(Kept { head: self.head(), bytes: self.bytes(), marks: Some(isostate_core::save::order_marks(&self.orders)) })
        }
    }

    impl PartialEq<Save> for Head {
        fn eq(&self, other: &Save) -> bool {
            *self == other.head()
        }
    }

    fn save(started: u64, year: i64) -> Save {
        Save { started, year, month: 0, seed: 7, orders: vec![Given { year: 1750, month: 0, order: people(1) }], waiting: Vec::new(), pad: 0 }
    }

    /// An edit by hand: a town's people grown.
    fn people(town: usize) -> Order {
        Order::ByHand { edit: isostate_core::edits::Edit::People { town, factor: 1.1 } }
    }

    fn scratch(name: &str) -> PathBuf {
        test_dir(&format!("saves-test-{name}"))
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn names() {
        let p = Path::new("x").join("island-7.isosave");
        assert_eq!(earlier(&p, 2), Path::new("x").join("island-7.2.isosave"));
        assert_eq!(previous(&p), Path::new("x").join("island-7.previous.isosave"));
        assert_eq!(game_before(&p, 1), previous(&p));
        assert_eq!(game_before(&p, 2), Path::new("x").join("island-7.previous.2.isosave"));
        // a planet's session, in a folder of its own, with its neighbours named after it
        let s = session(7);
        assert!(s.ends_with(Path::new("sandbox").join("island-7.isosave")));
        assert_ne!(session(7), session(8));
        let dir = s.parent().unwrap().to_path_buf();
        assert_eq!(earlier(&s, 1), dir.join("island-7.1.isosave"));
        assert_eq!(previous(&s), dir.join("island-7.previous.isosave"));
        assert_eq!(game_before(&s, 9), dir.join("island-7.previous.9.isosave"));
        assert_eq!(unread(&s), dir.join("island-7.unread.isosave"));
        assert_eq!(lock_file(&s), dir.join("island-7.isosave.lock"));
        assert_eq!(unread_before(&p, 1), unread(&p));
        assert_eq!(unread_before(&p, 2), Path::new("x").join("island-7.unread.2.isosave"));
        assert_eq!(lock_file(&p), Path::new("x").join("island-7.isosave.lock"));
    }

    #[test]
    fn a_games_folder_is_the_one_its_place_is_in() {
        let of = |place: &str| folder_among(Path::new(place), 7, PathBuf::from("D:/games"));
        assert_eq!(of("D:/games/sandbox/island-7.isosave"), PathBuf::from("D:/games"));
        assert_eq!(of("D:/mine/held.isosave"), PathBuf::from("D:/mine"));
        assert_eq!(of("held.isosave"), PathBuf::from(""));
        // a named file in a folder that happens to be called sandbox is no session
        assert_eq!(of("D:/sandbox/x.isosave"), PathBuf::from("D:/sandbox"));
        assert_eq!(of("D:/sandbox/island-7.isosave"), PathBuf::from("D:/sandbox"));
    }

    #[test]
    fn the_folder_is_the_players_own_or_beside_the_working_directory() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| PathBuf::from(v));
        // nothing to go by: beside the working directory
        assert_eq!(folder_from(env(&[])), PathBuf::from("matter-saves"));
        // the usual place for this system
        let usual = folder_from(env(&[("APPDATA", "D:/roaming"), ("HOME", "/home/x"), ("XDG_DATA_HOME", "/data/x")]));
        if cfg!(windows) {
            assert_eq!(usual, Path::new("D:/roaming").join("Isolated State").join("matter-saves"));
        } else if cfg!(target_os = "macos") {
            assert_eq!(usual, Path::new("/home/x/Library/Application Support/Isolated State/matter-saves"));
        } else {
            assert_eq!(usual, Path::new("/data/x/isolated-state/matter-saves"));
        }
        // a folder that was named wins
        assert_eq!(folder_from(env(&[("ISOSTATE_SAVES", "D:/games"), ("APPDATA", "D:/roaming")])), PathBuf::from("D:/games"));
    }

    /// A test program asked for the folder with none named answers with one of its own under the
    /// tests' root, and not with the player's place, whatever the system names (until 22 December
    /// 2026 it was the player's, for every test that ran after one that had removed the variable).
    #[test]
    fn a_test_program_never_finds_the_players_folder() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| PathBuf::from(v));
        let player = env(&[("APPDATA", "D:/roaming"), ("HOME", "/home/x"), ("XDG_DATA_HOME", "/data/x")]);
        let own = folder_in_tests(&player, Path::new("T:/temp"));
        assert_eq!(own, Path::new("T:/temp").join(format!("isostate-tests-{}", std::process::id())));
        assert_eq!(folder_in_tests(env(&[("ISOSTATE_SAVES", "D:/games"), ("APPDATA", "D:/roaming")]), Path::new("T:/temp")), PathBuf::from("D:/games"));
        // and as every test here is answered, with the variable truly absent
        let _absent = SavesNamed::new(None);
        assert_eq!(folder(), folder_in_tests(|_| None, &test_root()));
        assert!(session(7).starts_with(test_root()) && notes().starts_with(test_root()));
        let players = folder_from(|name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from));
        assert!(!folder().starts_with(&players), "the player's own place was the answer");
        if let Some(d) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            assert!(!folder().starts_with(d), "the folder is under APPDATA");
        }
    }

    /// The folder named for the program is named again when a test that changed it ends, in a
    /// panic too.
    #[test]
    fn a_test_puts_the_named_folder_back() {
        // (its turn is held throughout, so what is found is the runner's: the inner ones are made
        // by hand, since a second `new` here would wait for the first)
        let outer = SavesNamed::new(None);
        // (a folder among the tests' own, never made here: a test beside this one may be told it)
        let runners = test_root().join(format!("isostate-tests-{}-runner", std::process::id()));
        put_saves(Some(runners.as_os_str()));
        let turn = std::sync::Mutex::new(());
        let turn: &'static std::sync::Mutex<()> = Box::leak(Box::new(turn));
        let failed = std::panic::catch_unwind(|| {
            let _inner = SavesNamed { found: std::env::var_os("ISOSTATE_SAVES"), _turn: turn.lock().unwrap() };
            put_saves(None);
            std::panic::resume_unwind(Box::new("a test that fails"));
        });
        assert!(failed.is_err());
        assert_eq!(folder(), runners);
        let found = outer.found.clone();
        drop(outer);
        let again = SavesNamed::new(None);
        assert_eq!(again.found, found, "the runner's is back");
    }

    /// A run nobody is at, with no folder named, keeps its files and its planets in the folder for
    /// temporary files, never under the player's own (`aside`).
    #[test]
    fn a_run_nobody_is_at_keeps_out_of_the_players_folder() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| PathBuf::from(v));
        let line = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        let temp = Path::new("T:/temp");
        let player = env(&[("APPDATA", "D:/roaming"), ("HOME", "/home/x"), ("XDG_DATA_HOME", "/data/x")]);
        for nobody in ["--new --script settle", "--view markets", "--shots out", "--load a.json --shot a.png", "--page-shot p.png", "--wilds"] {
            let (saves, planets) = aside(&line(nobody), &player, temp).unwrap_or_else(|| panic!("{nobody}"));
            assert_eq!((saves.as_path(), planets.as_path()), (temp.join("isostate-unattended").as_path(), temp.join("isostate-globe").as_path()), "{nobody}");
            assert!(!saves.starts_with(folder_from(&player)) && !planets.starts_with(folder_from(&player)), "{nobody}");
        }
        // a folder of planets that was named is used, as ever
        assert_eq!(aside(&line("--script settle"), env(&[("ISOSTATE_GLOBE_CACHE", "E:/planets")]), temp).unwrap().1, PathBuf::from("E:/planets"));
        // the player's game, and a run whose folder is named, keep theirs
        assert_eq!(aside(&line("--new --seed 4"), &player, temp), None);
        assert_eq!(aside(&[], &player, temp), None);
        assert_eq!(aside(&line("--script settle"), env(&[("ISOSTATE_SAVES", "E:/saves")]), temp), None);
    }

    #[test]
    fn the_last_few_years_are_kept_and_nothing_else() {
        let dir = scratch("kept");
        let path = dir.join("deep").join("game.json");
        let mut s = Saver::new(path.clone());
        for year in 1750..=1756 {
            s.write(&save(1, year), true).unwrap();
        }
        // an order between years is written in place: the earlier ones stay as they are
        s.write(&save(1, 1756), false).unwrap();
        assert_eq!(files(path.parent().unwrap()), ["game.1.json", "game.2.json", "game.json"]);
        assert_eq!(read(&path).unwrap().year, 1756);
        assert_eq!(read(&earlier(&path, 1)).unwrap().year, 1755);
        assert_eq!(read(&earlier(&path, 2)).unwrap().year, 1754);
        assert_eq!(read(&path).unwrap(), save(1, 1756), "what is read is what was written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_game_sets_the_old_one_aside() {
        let dir = scratch("aside");
        let path = dir.join("game.json");
        let mut old = Saver::new(path.clone());
        for year in 1750..=1790 {
            old.write(&save(1, year), true).unwrap();
        }
        // the same game going on (after a load) keeps its history
        let mut same = Saver::new(path.clone());
        same.write(&save(1, 1791), true).unwrap();
        assert_eq!(read(&earlier(&path, 1)).unwrap().year, 1790);
        assert!(!previous(&path).exists());
        // a new game: the old one is whole in .previous, and its earlier years are gone
        let mut new = Saver::new(path.clone());
        new.write(&save(2, 1750), true).unwrap();
        assert_eq!(files(&dir), ["game.json", "game.previous.json"]);
        assert_eq!(read(&previous(&path)).unwrap(), save(1, 1791));
        assert_eq!(read(&path).unwrap().started, 2);
        new.write(&save(2, 1751), true).unwrap();
        assert_eq!(files(&dir), ["game.1.json", "game.json", "game.previous.json"]);
        assert_eq!(read(&previous(&path)).unwrap().year, 1791, "the game set aside is left alone after that");
        // more new games: the last few set aside are all kept, the newest first, and no more than that
        for started in 3..=13 {
            Saver::new(path.clone()).write(&save(started, 1750), true).unwrap();
        }
        let mut kept: Vec<String> = (2..=GAMES_KEPT).map(|n| format!("game.previous.{n}.json")).collect();
        kept.insert(0, "game.json".into());
        kept.push("game.previous.json".into());
        assert_eq!(files(&dir), kept);
        assert_eq!(read(&path).unwrap().started, 13);
        assert_eq!(read(&previous(&path)).unwrap().started, 12);
        assert_eq!(read(&game_before(&path, 2)).unwrap().started, 11);
        assert_eq!(read(&game_before(&path, GAMES_KEPT)).unwrap().started, 13 - GAMES_KEPT as u64);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A game nobody gave an order in: what a test start leaves.
    fn idle(started: u64, year: i64) -> Save {
        Save { orders: Vec::new(), ..save(started, year) }
    }

    /// A game taken back to before an edit and given another, saved when the
    /// save of the first is still in its place (the keeper writes only the
    /// last of the saves asked for while it writes): the two hold as many
    /// edits and stand at the same month, but the first is in no other file,
    /// so it is set aside whole. A game played on with an edit more is not.
    #[test]
    fn a_game_taken_back_and_given_another_edit_sets_the_first_aside() {
        let dir = scratch("taken-back");
        let path = dir.join("game.json");
        let first = Save { orders: vec![Given { year: 1750, month: 0, order: people(1) }, Given { year: 1752, month: 3, order: people(2) }], ..save(1, 1752) };
        let other = Save { orders: vec![Given { year: 1750, month: 0, order: people(1) }, Given { year: 1752, month: 3, order: people(3) }], ..save(1, 1752) };
        let on = Save { orders: vec![Given { year: 1750, month: 0, order: people(1) }, Given { year: 1752, month: 3, order: people(3) }, Given { year: 1753, month: 1, order: people(4) }], ..save(1, 1753) };
        let mut s = Saver::new(path.clone());
        s.write(&first, false).unwrap();
        // the take-back: the saver looks again at what is in its place
        s.look_again();
        s.write(&other, false).unwrap();
        assert_eq!(read(&previous(&path)).unwrap(), first, "the game with the first edit is set aside");
        assert_eq!(read(&path).unwrap(), other);
        // played on from there: an edit more, and nothing more set aside
        s.look_again();
        s.write(&on, false).unwrap();
        assert_eq!(read(&previous(&path)).unwrap(), first);
        assert!(!game_before(&path, 2).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_game_with_no_orders_takes_no_place_among_those_kept() {
        let dir = scratch("idle");
        let path = dir.join("game.json");
        let mut played = Saver::new(path.clone());
        for year in 1750..=1790 {
            played.write(&save(1, year), true).unwrap();
        }
        assert!(holds_orders(&save(1, 1790).head()) && !holds_orders(&idle(2, 1750).head()));
        assert!(holds_orders(&Save { waiting: vec![people(2)], ..idle(2, 1750) }.head()), "an order that waits is the player's too");
        // a dozen games that nobody gave an order in are started on the island, each played some years
        for started in 2..=13 {
            let mut s = Saver::new(path.clone());
            for year in 1750..=1754 {
                s.write(&idle(started, year), true).unwrap();
            }
        }
        // the played game was set aside by the first of them and is there still: the others took no place
        assert_eq!(files(&dir), ["game.1.json", "game.2.json", "game.json", "game.previous.json"]);
        assert_eq!(read(&previous(&path)).unwrap(), save(1, 1790));
        assert_eq!(read(&path).unwrap(), idle(13, 1754));
        // and the played game set aside is not pushed out by a game with orders either, until nine have followed it
        Saver::new(path.clone()).write(&save(14, 1750), false).unwrap();
        assert_eq!(read(&previous(&path)).unwrap(), save(1, 1790), "the idle game before it was not set aside");
        assert!(!game_before(&path, 2).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_write_stopped_at_any_moment_leaves_a_whole_latest_save() {
        // what is in the game's place before the write, what is written, at a year's end or not,
        // and how many games had been set aside there before
        let old = save(1, 1790);
        let another_way = Save { orders: vec![Given { year: 1750, month: 0, order: people(2) }], ..save(1, 1788) };
        let cases: [(&str, Save, Save, bool, usize); 8] = [
            ("the same game, taken back two years and played another way", old.clone(), another_way.clone(), true, 2),
            ("the same game, with an order that could not be given again, by an order", old.clone(), Save { orders: Vec::new(), ..save(1, 1790) }, false, GAMES_KEPT),
            ("the same game, a year on", old.clone(), save(1, 1791), true, 2),
            ("the same game, an order given", old.clone(), save(1, 1790), false, 2),
            ("a new game over a played one", old.clone(), save(2, 1750), true, 2),
            ("a new game over a played one, by an order", old.clone(), save(2, 1750), false, 2),
            ("a new game over a played one, with as many set aside before as are kept", old.clone(), save(2, 1750), true, GAMES_KEPT),
            ("a new game over one nobody gave an order in", idle(1, 1790), save(2, 1750), true, 2),
        ];
        for (what, before, new, year_end, aside_before) in &cases {
            let earlier_games: Vec<u64> = (1..=*aside_before as u64).map(|n| 100 + n).collect();
            let mut stopped = 0;
            for stop in 1.. {
                let dir = scratch("stopped");
                let path = dir.join("game.json");
                let mut first = Saver::new(path.clone());
                for year in 1787..=before.year {
                    first.write(&Save { year, ..before.clone() }, true).unwrap();
                }
                // games were set aside here before, and must come through as they were
                for (n, started) in earlier_games.iter().enumerate() {
                    std::fs::write(game_before(&path, n + 1), save(*started, 1760).bytes()).unwrap();
                }

                let mut s = Saver::new(path.clone());
                s.stop_before = Some(stop);
                let wrote = s.write(new, *year_end);
                if wrote.is_ok() {
                    assert!(stop > 2, "{what}: a write has at least the two steps of writing and renaming");
                    let _ = std::fs::remove_dir_all(&dir);
                    break;
                }
                stopped += 1;
                assert_eq!(wrote.unwrap_err(), STOPPED);
                let when = format!("{what}, stopped before step {stop}");
                // the latest is whole, and is the game that was there or the one being written
                let latest = read(&path).unwrap_or_else(|e| panic!("{when}: there is no latest save ({e})"));
                assert!(latest == *before || latest == *new, "{when}: the latest is neither the old save nor the new");
                // a played game that was there can still be found, whole
                let set_aside = holds_orders(&before.head()) && (before.started != new.started || new.head().edits < before.head().edits || (new.year, new.month) < (before.year, before.month));
                if set_aside {
                    let found = latest == *before || (1..=GAMES_KEPT).any(|n| read(&game_before(&path, n)).is_ok_and(|g| g == *before));
                    assert!(found, "{when}: the game that was there is nowhere");
                }
                assert!(read_latest(&path).is_some());

                // the game is started again and saved: it ends as it would have with no crash
                Saver::new(path.clone()).write(new, *year_end).unwrap_or_else(|e| panic!("{when}, and then saved again: {e}"));
                assert_eq!(read(&path).unwrap(), *new, "{when}");
                let aside: Vec<u64> = (1..=GAMES_KEPT).filter_map(|n| read(&game_before(&path, n)).ok()).map(|g| g.started).collect();
                if set_aside {
                    // set aside once, not once for the write that stopped and again for the one that did
                    // not; and of those set aside before, only the oldest is let go, if there is no room
                    let mut want = vec![before.started];
                    want.extend(earlier_games.iter().take(GAMES_KEPT - 1));
                    assert_eq!(aside, want, "{when}");
                    assert_eq!(read(&previous(&path)).unwrap(), *before);
                } else {
                    assert_eq!(aside, earlier_games, "{when}");
                }
                // the years kept beside the latest are its own game's, and no year is there twice
                let years: Vec<(u64, i64)> = (1..=KEPT).filter_map(|n| read(&earlier(&path, n)).ok()).map(|g| (g.started, g.year)).collect();
                assert!(years.iter().all(|&(started, _)| started == new.started), "{when}: {years:?}");
                assert!(years.windows(2).all(|w| w[0].1 > w[1].1), "{when}: {years:?}");
                let _ = std::fs::remove_dir_all(&dir);
            }
            assert!(stopped >= 2, "{what}: the write was stopped {stopped} times");
        }
    }

    /// A game with `n` orders in it: the size of a busy game's save, so that
    /// a write of it takes long enough to be killed in.
    fn busy(started: u64, n: usize) -> Save {
        let orders = (0..n).map(|i| Given { year: 1750 + (i as i64 / 40).min(150), month: 0, order: people(i) }).collect();
        Save { orders, year: 1750 + (n as i64 / 40).min(150), pad: n * 100, ..save(started, 1750) }
    }

    /// Not a check of its own: the copy of the game that
    /// `a_game_killed_while_it_saves_leaves_a_whole_latest_save` starts and
    /// kills. It takes the place as a game does, goes on with the newest save
    /// that can be read (or begins a new game over it, if told to), and saves
    /// without rest, an order and then a year's end, until it is killed.
    #[test]
    #[ignore = "started, and killed, by a_game_killed_while_it_saves_leaves_a_whole_latest_save"]
    fn the_copy_that_is_killed() {
        let Some(dir) = std::env::var_os("ISOSTATE_KILLED_IN").filter(|v| !v.is_empty()) else { return };
        let path = PathBuf::from(dir).join("game.json");
        let mut s = match Saver::claim(path.clone()) {
            Ok(s) => s,
            Err(held) => {
                eprintln!("the copy before this one was killed, and its place is still held: {held:?}");
                std::process::exit(3);
            }
        };
        let (was, _, passed) = read_latest(&path).expect("there is a save to go on with");
        assert!(passed.is_empty(), "the latest could not be read: {passed:?}");
        let new = std::env::var_os("ISOSTATE_KILLED_NEW").is_some();
        let (started, mut n) = if new { (was.started + 1, 1500) } else { (was.started, was.edits) };
        loop {
            n += 1;
            s.write(&busy(started, n), false).unwrap();
            s.write(&busy(started, n), true).unwrap();
        }
    }

    #[test]
    fn a_write_does_only_the_work_it_must() {
        // what a write costs is counted here in what it does to the folder, which no busy machine
        // changes (the time it takes is measured by the test below, run by hand): after its first
        // write, which may find another game to set aside, a game's write puts one new file in the
        // latest's place, and at a year's end first copies the latest aside, moving the years kept
        // up a place to make room for it
        let dir = scratch("work");
        let path = dir.join("game.json");
        let mut s = Saver::new(path.clone());
        s.write(&busy(1, 75), true).unwrap();
        let mut year_ends = Vec::new();
        for n in 1..=6 {
            s.write(&busy(1, 75 + n), true).unwrap();
            year_ends.push(s.steps);
            s.write(&busy(1, 75 + n), false).unwrap();
            // an order: the new file written, and renamed into the latest's place
            assert_eq!(s.steps, 2, "after an order in write {n}");
        }
        // a year's end, as the years kept fill: the new file, the copy and the rename (3) with none
        // kept yet, then a rename more for each kept, until KEPT (3) are and the oldest is let go
        assert_eq!(year_ends, [3, 4, 4, 4, 4, 4]);
        assert_eq!(files(&dir), ["game.1.json", "game.2.json", "game.json"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A measurement of speed, so not run with the rest: a machine busy enough
    /// fails it whatever the code does. Run it alone, by hand:
    /// `cargo test -p isostate-viewer saving_a_busy_game -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement of speed: run alone with cargo test -p isostate-viewer saving_a_busy_game -- --ignored --nocapture"]
    fn saving_a_busy_game_takes_a_small_part_of_a_year() {
        // a year at the clock's fastest is half a second, and the simulation's thread writes the save
        // after it has handed the year over: what the writing costs (a file written and put on the
        // disk, the latest copied aside and put on the disk, four renames) must stay a small part of that
        // a game with an order every other year, and one busier than any will be (the largest a save gets)
        for first in [75, 8000] {
            let dir = scratch("timed");
            let path = dir.join("game.json");
            let size = busy(1, first).bytes().len();
            assert!(size > if first == 8000 { 300_000 } else { 3_000 }, "{size}");
            let mut s = Saver::new(path.clone());
            s.write(&busy(1, first), true).unwrap();
            let (mut year_ends, mut orders) = (Vec::new(), Vec::new());
            for n in 1..=40 {
                let t0 = std::time::Instant::now();
                s.write(&busy(1, first + n), true).unwrap();
                year_ends.push(t0.elapsed().as_secs_f32() * 1000.0);
                let t0 = std::time::Instant::now();
                s.write(&busy(1, first + n), false).unwrap();
                orders.push(t0.elapsed().as_secs_f32() * 1000.0);
            }
            // and reading one, which a start does once and a save's first write once more
            let t0 = std::time::Instant::now();
            read(&path).unwrap();
            let reading = t0.elapsed().as_secs_f32() * 1000.0;
            let middle = |v: &mut Vec<f32>| {
                v.sort_by(|a, b| a.total_cmp(b));
                (v[v.len() / 2], v[v.len() - 1])
            };
            let (year_end, year_end_worst) = middle(&mut year_ends);
            let (order, order_worst) = middle(&mut orders);
            println!("a save of {} kilobytes: at a year's end {year_end:.1} ms (the slowest {year_end_worst:.1}), after an order {order:.1} ms (the slowest {order_worst:.1}), read in {reading:.1} ms", size / 1000);
            assert!(year_end < 100.0 && order < 100.0, "a save takes {year_end:.0} ms at a year's end and {order:.0} ms after an order");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_game_killed_while_it_saves_leaves_a_whole_latest_save() {
        let dir = scratch("killed");
        let path = dir.join("game.json");
        Saver::new(path.clone()).write(&busy(1, 1500), true).unwrap();
        let mut last = read(&path).unwrap();
        let mut aside: Vec<Head> = Vec::new();
        let mut in_a_write = 0;
        // thirty-six copies of the game, each killed where it stands a few milliseconds after it has got
        // going; every third begins a new game over the one before, more of them than games are kept
        for round in 0..36u64 {
            let new = round % 3 == 2;
            let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
            cmd.args(["--ignored", "--exact", "saves::tests::the_copy_that_is_killed", "--nocapture"]).env("ISOSTATE_KILLED_IN", &dir).env_remove("ISOSTATE_KILLED_NEW");
            cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            if new {
                cmd.env("ISOSTATE_KILLED_NEW", "1");
            }
            let mut child = cmd.spawn().unwrap();
            // it has the place and is saving when the latest is no longer the one it found
            let saving = waited_for(300.0, || {
                if read(&path).is_ok_and(|now| now == last) {
                    assert!(child.try_wait().unwrap().is_none(), "round {round}: the copy ended by itself: a lock left by the one killed before it kept it out, or it could not go on with what was left");
                    return false;
                }
                true
            });
            if !saving {
                let _ = child.kill();
                panic!("{}", gave_up(300.0, &format!("round {round}: for the copy to begin saving")));
            }
            // (a time that differs from round to round, and is not a round number of saves)
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos() as u64;
            std::thread::sleep(std::time::Duration::from_micros(500 + (nanos / 7 + round * 2_113) % 40_000));
            child.kill().unwrap();
            child.wait().unwrap();

            let when = format!("round {round}{}", if new { ", a new game" } else { "" });
            // the latest is whole, and is the game that was being played, no further back than it had been seen
            let latest = read(&path).unwrap_or_else(|e| panic!("{when}: there is no latest save ({e})"));
            assert_eq!(latest, busy(latest.started, latest.edits), "{when}: the latest is not a save the game wrote");
            // every file set aside is whole
            let there: Vec<Head> = (1..=GAMES_KEPT).filter(|&n| game_before(&path, n).exists()).map(|n| read(&game_before(&path, n)).unwrap_or_else(|e| panic!("{when}: a game set aside is not whole ({e})"))).collect();
            if new {
                // the game before it is the latest still, or is set aside whole, exactly as it was left
                assert!(latest.started == last.started + 1 || latest == last, "{when}: the latest is neither game");
                assert!(latest == last || there.first() == Some(&last), "{when}: the game that was there was not set aside as it stood");
                // (it may have been set aside and the copy killed before the new game took its place)
                if there.first() == Some(&last) && aside.first() != Some(&last) {
                    aside.insert(0, last.clone());
                }
            } else {
                assert!(latest.started == last.started && latest.edits >= last.edits, "{when}: the game went back, from {} orders to {}", last.edits, latest.edits);
            }
            // the games set aside before are all still there, in their order; a copy killed while it made
            // room among as many as are kept may have let the oldest go, and no more than that
            assert!(there.len() <= aside.len() && there.len() + 1 >= aside.len().min(GAMES_KEPT), "{when}: {} games had been set aside and {} are there", aside.len(), there.len());
            assert!(there[..] == aside[..there.len()], "{when}: the games set aside are not the ones that were, in their order");
            aside.truncate(there.len());
            // every earlier year kept is whole, and of the game in the latest's place
            for n in 1..=KEPT {
                if earlier(&path, n).exists() {
                    let year = read(&earlier(&path, n)).unwrap_or_else(|e| panic!("{when}: an earlier year is not whole ({e})"));
                    assert_eq!(year.started, latest.started, "{when}: an earlier year of another game is beside the latest");
                }
            }
            // nothing is in the folder but what a game keeps there, and at most what one write was in the middle of
            let known = |name: &str| name == "game.json" || name == "game.json.lock" || name == "game.writing.json" || name.ends_with(".copying.json")
                || (1..=KEPT).any(|n| name == format!("game.{n}.json")) || name == "game.previous.json" || (2..=GAMES_KEPT).any(|n| name == format!("game.previous.{n}.json"));
            let there = files(&dir);
            assert!(there.iter().all(|name| known(name)), "{when}: {there:?}");
            if there.iter().any(|name| name == "game.writing.json" || name.ends_with(".copying.json")) {
                in_a_write += 1;
            }
            last = latest;
        }
        assert!(aside.len() >= GAMES_KEPT, "few of the new games got as far as their first save: {}", aside.len());
        // (not every kill lands in the middle of a write, but if none did this showed nothing)
        assert!(in_a_write >= 3, "only {in_a_write} of 36 copies were killed in the middle of a write");
        // what the last one left in the middle of is cleared by the next save, and the game goes on
        let mut s = Saver::claim(path.clone()).unwrap();
        s.write(&busy(last.started, last.edits + 1), true).unwrap();
        assert!(!files(&dir).iter().any(|name| name == "game.writing.json"));
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_copy_cannot_take_the_place_and_a_crash_does_not_keep_it() {
        let dir = scratch("lock");
        let path = dir.join("deep").join("game.json");
        assert_eq!(lock_file(&path), dir.join("deep").join("game.json.lock"));
        let mut first = Saver::claim(path.clone()).unwrap();
        assert!(first.locked());
        first.write(&save(1, 1750), true).unwrap();
        // a second copy is told so, and has written nothing
        assert_eq!(Saver::claim(path.clone()).err(), Some(Held::ByAnother));
        assert_eq!(files(path.parent().unwrap()), ["game.json", "game.json.lock"]);
        assert_eq!(read(&path).unwrap(), save(1, 1750));
        // a place beside it is another place
        assert!(Saver::claim(dir.join("deep").join("other.json")).is_ok());
        // the first copy closes (its game left for the menu): the next gets the place
        drop(first);
        let second = Saver::claim(path.clone()).unwrap();
        assert!(second.locked());
        // the lock's file is left behind when a game ends, as a crash leaves it; it keeps nobody out
        drop(second);
        assert!(lock_file(&path).exists());
        assert!(std::fs::read_to_string(lock_file(&path)).unwrap().contains("may be deleted"));
        let third = Saver::claim(path.clone()).unwrap();
        assert!(third.locked());
        // a place where nothing can be written: its folder is a file
        std::fs::write(dir.join("notes.txt"), "not a folder").unwrap();
        match Saver::claim(dir.join("notes.txt").join("game.json")) {
            Err(Held::Unwritable(_)) => {}
            other => panic!("a place inside a file was taken: {:?}", other.map(|s| s.path)),
        }
        drop(third);
        // a write stopped half done (21 December 2026: a script stopped in the middle of a year's
        // save left game.writing.json and game.1.copying.json): the second copy may not touch them
        // while the first holds the place, and the next copy to take it clears them, the save whole
        let fourth = Saver::claim(path.clone()).unwrap();
        for left in left_half_done(&path) {
            std::fs::write(&left, "half").unwrap();
        }
        assert_eq!(Saver::claim(path.clone()).err(), Some(Held::ByAnother));
        assert!(left_half_done(&path).iter().all(|p| p.exists()));
        drop(fourth);
        let fifth = Saver::claim(path.clone()).unwrap();
        assert!(left_half_done(&path).iter().all(|p| !p.exists()), "{:?}", files(path.parent().unwrap()));
        assert_eq!(read(&path).unwrap(), save(1, 1750));
        drop(fifth);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_file_that_cannot_be_read_does_not_take_the_place_of_the_first() {
        let dir = scratch("unread");
        let path = dir.join("game.json");
        std::fs::create_dir_all(&dir).unwrap();
        for (n, junk) in ["one", "two", "three", "four"].iter().enumerate() {
            std::fs::write(&path, junk).unwrap();
            Saver::new(path.clone()).write(&save(n as u64, 1750), false).unwrap();
        }
        assert_eq!(files(&dir), ["game.json", "game.unread.2.json", "game.unread.json"]);
        assert_eq!(std::fs::read_to_string(unread(&path)).unwrap(), "four");
        assert_eq!(std::fs::read_to_string(unread_before(&path, 2)).unwrap(), "three");
        // a file that is no saved game is such a file: it is not opened, and not written over
        let wild = b"not a saved game at all".to_vec();
        std::fs::write(&path, &wild).unwrap();
        assert!(read(&path).unwrap_err().contains("not a saved game"));
        assert!(read_latest(&path).is_none());
        Saver::new(path.clone()).write(&save(10, 1750), false).unwrap();
        assert_eq!(std::fs::read(unread(&path)).unwrap(), wild);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_place_that_cannot_be_written_is_refused_before_anything_is_played() {
        let dir = scratch("unwritable");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "not a folder").unwrap();
        let e = may_keep(&dir.join("notes.txt").join("game.json")).unwrap_err();
        assert!(e.starts_with("a game cannot be kept in ") && e.contains("because nothing can be written in ") && e.ends_with("name a file in a folder that can be written"), "{e}");
        let e = may_keep(&dir).unwrap_err();
        assert!(e.ends_with("is a folder, and --save needs the name of a file: name one inside it"), "{e}");
        let e = may_keep(&dir.join("notes.txt")).unwrap_err();
        assert!(e.contains("not a saved game") && e.ends_with("name another file"), "{e}");
        // a free place in a folder still to be made is fine, and asking leaves nothing but the folder
        assert_eq!(may_keep(&dir.join("new").join("game.json")), Ok(()));
        assert_eq!(files(&dir.join("new")), Vec::<String>::new());
        assert_eq!(files(&dir), ["new", "notes.txt"]);
        assert_eq!(std::fs::read_to_string(dir.join("notes.txt")).unwrap(), "not a folder");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_spoiled_save_falls_back_to_the_one_before() {
        let dir = scratch("spoiled");
        let path = dir.join("game.json");
        assert!(read_latest(&path).is_none(), "no save, nothing to go on from");
        let mut s = Saver::new(path.clone());
        for year in 1750..=1752 {
            s.write(&save(1, year), true).unwrap();
        }
        let (got, from, passed) = read_latest(&path).unwrap();
        assert_eq!((got.year, from.clone(), passed.len()), (1752, path.clone(), 0));
        // half a file, as a write cut short without the rename would have left
        std::fs::write(&path, &save(1, 1752).bytes()[..40]).unwrap();
        let (got, from, passed) = read_latest(&path).unwrap();
        assert_eq!((got.year, from), (1751, earlier(&path, 1)));
        assert_eq!(passed.len(), 1);
        assert!(passed[0].contains("ends"), "{}", passed[0]);
        // the next write sets the spoiled file aside and does not stop; the years kept stay as they were
        let mut again = Saver::new(path.clone());
        again.write(&got, true).unwrap();
        assert_eq!(read(&path).unwrap().year, 1751);
        assert_eq!(std::fs::read(unread(&path)).unwrap().len(), 40);
        assert_eq!(read(&earlier(&path, 1)).unwrap().year, 1751);
        assert_eq!(read(&earlier(&path, 2)).unwrap().year, 1750);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_game_begun_when_the_latest_cannot_be_read_sets_the_earlier_save_aside() {
        // a played game whose latest save was spoiled from outside: the card offers the year before
        // it ("The last save could not be read, so this is an earlier one") and New game beside it
        let dir = scratch("spoiled-new");
        let path = dir.join("game.json");
        let mut s = Saver::new(path.clone());
        for year in 1750..=1790 {
            s.write(&save(1, year), true).unwrap();
        }
        std::fs::write(&path, &save(1, 1790).bytes()[..40]).unwrap();
        assert_eq!(read_latest(&path).unwrap().0, save(1, 1789));
        // New game is chosen, and the new game is played for longer than earlier years are kept
        let mut new = Saver::new(path.clone());
        new.write(&save(2, 1750), false).unwrap();
        // the played game is set aside whole, as its latest would have been: the newest year of it that can be read
        assert_eq!(read(&previous(&path)).unwrap(), save(1, 1789), "the game that was there is nowhere but among the years kept");
        assert_eq!(files(&dir), ["game.json", "game.previous.json", "game.unread.json"]);
        for year in 1751..=1760 {
            new.write(&save(2, year), true).unwrap();
        }
        assert_eq!(read(&previous(&path)).unwrap(), save(1, 1789), "the years of the new game pushed the old one out");
        assert_eq!(std::fs::read(unread(&path)).unwrap().len(), 40);
        assert_eq!(files(&dir), ["game.1.json", "game.2.json", "game.json", "game.previous.json", "game.unread.json"]);
        assert!((1..=KEPT).all(|n| read(&earlier(&path, n)).unwrap().started == 2));

        // the same with no file at all in the latest's place (a write that set the spoiled one aside and then died)
        let dir2 = scratch("spoiled-gone");
        let path2 = dir2.join("game.json");
        let mut s = Saver::new(path2.clone());
        for year in 1750..=1790 {
            s.write(&save(1, year), true).unwrap();
        }
        std::fs::remove_file(&path2).unwrap();
        let mut new = Saver::new(path2.clone());
        for year in 1750..=1760 {
            new.write(&save(2, year), true).unwrap();
        }
        assert_eq!(read(&previous(&path2)).unwrap(), save(1, 1789));
        // and the same game going on from the earlier save keeps its years and sets nothing aside
        let dir3 = scratch("spoiled-on");
        let path3 = dir3.join("game.json");
        let mut s = Saver::new(path3.clone());
        for year in 1750..=1790 {
            s.write(&save(1, year), true).unwrap();
        }
        std::fs::write(&path3, "junk").unwrap();
        Saver::new(path3.clone()).write(&save(1, 1790), true).unwrap();
        assert!(!previous(&path3).exists());
        assert_eq!((1..=KEPT).map(|n| read(&earlier(&path3, n)).unwrap().year).collect::<Vec<_>>(), [1789, 1788]);
        for d in [dir, dir2, dir3] {
            let _ = std::fs::remove_dir_all(&d);
        }

        // that first write of the new game, stopped before each of its steps as a crash would stop it: the
        // played game can be found whole at every one, and saving again ends as if nothing had happened
        let mut stopped = 0;
        for stop in 1.. {
            let dir = scratch("spoiled-stopped");
            let path = dir.join("game.json");
            let mut s = Saver::new(path.clone());
            for year in 1785..=1790 {
                s.write(&save(1, year), true).unwrap();
            }
            std::fs::write(&path, "junk").unwrap();
            let mut new = Saver::new(path.clone());
            new.stop_before = Some(stop);
            let wrote = new.write(&save(2, 1750), true);
            if wrote.is_ok() {
                let _ = std::fs::remove_dir_all(&dir);
                break;
            }
            stopped += 1;
            let found = || (1..=KEPT).map(|n| earlier(&path, n)).chain([previous(&path)]).any(|p| read(&p).is_ok_and(|g| g == save(1, 1789)));
            assert!(found(), "stopped before step {stop}: the played game is nowhere");
            Saver::new(path.clone()).write(&save(2, 1750), true).unwrap();
            assert_eq!(read(&path).unwrap(), save(2, 1750));
            assert_eq!(read(&previous(&path)).unwrap(), save(1, 1789), "stopped before step {stop}, and saved again");
            assert!(!game_before(&path, 2).exists(), "stopped before step {stop}: the game was set aside twice");
            assert_eq!(std::fs::read_to_string(unread(&path)).unwrap(), "junk");
            assert!(!unread_before(&path, 2).exists() && !earlier(&path, 1).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(stopped >= 5, "the write was stopped {stopped} times");
    }

    #[test]
    fn a_save_of_a_later_version_is_not_pushed_out_by_the_years() {
        let dir = scratch("later");
        let path = dir.join("game.json");
        std::fs::create_dir_all(&dir).unwrap();
        let mut later = save(1, 1790).bytes();
        later[8..12].copy_from_slice(&(isostate_core::state_file::LAYOUT + 1).to_le_bytes());
        std::fs::write(&path, &later).unwrap();
        assert!(read_latest(&path).is_none(), "this version cannot go on with it");
        // a new game is played on the island for longer than earlier years are kept
        let mut s = Saver::new(path.clone());
        s.write(&save(2, 1750), false).unwrap();
        for year in 1751..=1760 {
            s.write(&save(2, year), true).unwrap();
        }
        assert_eq!(std::fs::read(unread(&path)).unwrap(), later);
        assert_eq!(files(&dir), ["game.1.json", "game.2.json", "game.json", "game.unread.json"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_or_somebody_elses_file_is_left_alone() {
        let dir = scratch("alone");
        let folder = dir.join("runs");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("run.bin"), b"a recorded run").unwrap();
        // a folder is not renamed out of the way, and nothing is left beside it
        let e = Saver::new(folder.clone()).write(&save(1, 1750), true).unwrap_err();
        assert!(e.contains("not the name of a file"), "{e}");
        assert!(Saver::new(PathBuf::new()).write(&save(1, 1750), true).is_err());
        assert_eq!(files(&dir), ["runs"]);
        assert_eq!(files(&folder), ["run.bin"]);
        // a place named with --save: free, or a saved game, and nothing else
        let run = folder.join("run.bin");
        assert!(may_keep(&run).unwrap_err().contains("not a saved game"));
        assert!(may_keep(&folder).is_err());
        // what is read as a saved game and is a folder, or is no text at all, is said to be that, in the game's words
        assert!(read(&folder).unwrap_err().ends_with("runs: not a saved game: it is a folder, and a saved game is a file in one"));
        std::fs::write(folder.join("picture.png"), [0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00]).unwrap();
        assert!(read(&folder.join("picture.png")).unwrap_err().contains("not a saved game"));
        std::fs::remove_file(folder.join("picture.png")).unwrap();
        assert!(may_keep(Path::new("")).unwrap_err().contains("needs the name"));
        assert!(may_keep(&folder.join("new.json")).is_ok());
        let mine = folder.join("mine.json");
        Saver::new(mine.clone()).write(&save(1, 1750), true).unwrap();
        assert!(may_keep(&mine).is_ok());
        // a write that fails part of the way leaves no half-written file: here
        // an earlier year cannot move up, its name being taken by a folder
        std::fs::write(earlier(&mine, 1), b"").unwrap();
        std::fs::create_dir_all(earlier(&mine, KEPT)).unwrap();
        std::fs::write(earlier(&mine, KEPT).join("x"), b"x").unwrap();
        assert!(Saver::new(mine.clone()).write(&save(1, 1751), true).is_err());
        assert_eq!(files(&folder), ["mine.1.json", "mine.2.json", "mine.json", "run.bin"]);
        assert_eq!(read(&mine).unwrap().year, 1750, "the latest is still the one before");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_game_starts_the_program_again_without_the_save() {
        // the save that was loaded is of island 11, whatever the arguments said
        let args: Vec<String> = ["--load", "a b.json", "--size", "1280x800", "--advance", "5"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&args, 11, "half"), ["--size", "1280x800", "--seed", "11", "--new"]);
        assert_eq!(new_game_args(&["--new".to_string()], 7, "half"), ["--seed", "7", "--new"]);
        // a script is of the game on the table, and --sandbox is asked for no more
        let args: Vec<String> = ["--sandbox", "--keep", "--script", "click:Begin again", "--size", "900x600"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&args, 7, "half"), ["--keep", "--size", "900x600", "--seed", "7", "--new"]);
        // a place that was named goes on being the place
        let args: Vec<String> = ["--save", "mine.json", "--seed", "9"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&args, 9, "half"), ["--save", "mine.json", "--seed", "9", "--new"]);
        // and the last year that was asked for goes on being asked for (with none, a new game runs to 2050)
        let args: Vec<String> = ["--to", "1950", "--load", "old.json"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&args, 7, "half"), ["--to", "1950", "--seed", "7", "--new"]);
        // the start is the button's, the one the game on the table began from: landfall, settled whole or half settled
        let args: Vec<String> = ["--landfall", "--to", "1950"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&args, 7, "landfall"), ["--to", "1950", "--seed", "7", "--new", "--landfall"]);
        assert_eq!(new_game_args(&args, 7, "half"), ["--to", "1950", "--seed", "7", "--new"]);
        assert_eq!(new_game_args(&args, 7, "settled"), ["--to", "1950", "--seed", "7", "--new", "--settled"]);
        // and the start's switches go with the start: a colony alone begun again is a colony as it comes
        let alone: Vec<String> = ["--landfall", "--settlers", "off", "--ideas-by-sea", "off", "--size", "1280x720"].iter().map(|s| s.to_string()).collect();
        assert_eq!(new_game_args(&alone, 7, "landfall"), ["--size", "1280x720", "--seed", "7", "--new", "--landfall"]);
        assert_eq!(switch_words(isostate_core::save::Switches { settlers: Some(false), ideas_by_sea: Some(false), experimental: false }), ["no settlers", "no technology from abroad"]);
        assert_eq!(switch_words(isostate_core::save::Switches { experimental: true, ..Default::default() }), ["experimental rules"]);
        assert!(switch_words(isostate_core::save::Switches::default()).is_empty());
    }

    #[test]
    fn a_saved_game_is_named_by_when_its_game_began_and_has_its_own_name_until_given_one() {
        let dir = test_dir("names");
        assert_eq!(save_name(None, 7), "Planet 7");
        assert!(name_given(&dir, 100).is_none());
        set_name(&dir, 100, "  The long game\t ").unwrap();
        set_name(&dir, 200, "Trying rivers").unwrap();
        assert_eq!(name_given(&dir, 100).as_deref(), Some("The long game"));
        assert_eq!(save_name(name_given(&dir, 100).as_deref(), 7), "The long game");
        // named again, and let go: it has its own name once more, and the other keeps its
        set_name(&dir, 100, "Again").unwrap();
        assert_eq!(names_in(&dir), vec![(200, "Trying rivers".to_string()), (100, "Again".to_string())]);
        set_name(&dir, 100, "").unwrap();
        assert!(name_given(&dir, 100).is_none());
        assert_eq!(name_given(&dir, 200).as_deref(), Some("Trying rivers"));
        // no longer than it may be
        set_name(&dir, 300, &"x".repeat(90)).unwrap();
        assert_eq!(name_given(&dir, 300).map(|n| n.len()), Some(NAME_LONGEST));
        // and the names stand as they were
        assert_eq!(name_given(&dir, 200).as_deref(), Some("Trying rivers"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
