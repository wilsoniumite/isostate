//! A note in her own words, kept where she stands (N). Whoever is at the
//! window presses N in a live game, a sandbox or a recorded run, and one line
//! opens over the game to type in: Enter keeps it, Escape drops it. The clock
//! stops while the line is open and goes on as it was after. What is kept is
//! her words exactly as typed, with where she stood: the island and its
//! rules, the year and month on the clock and its speed, the season drawn and
//! what set it, where the camera was (enough to stand there again: `--season`,
//! `--at`, `--yaw`, `--pitch`, `--dist`), the town or square chosen and what
//! lay under the pointer, what the view followed, the panel and the map view
//! open, the window and how its last frames came, the session the game is kept
//! in, the sitting's log (diagnostics.rs), the build's commit and the time; and
//! a picture of the screen as it stood before the line opened. A toast says it
//! was kept and how many there are today.
//!
//! Each note is one small text file and one picture, named by the day and its
//! number in the day (`2026-11-26-03.txt` and `.png`), in a folder of their
//! own beside the sessions (`saves::notes`). The managing session reads them
//! there and files the words in docs/BACKLOG.md.
//!
//! The card (Lexi 79): "Gameplay note:" at its top left, **Notes from this
//! build** at its top right, which lists the notes already kept with this build
//! and where they are, the line under them, and at its foot on the right
//! **Include a screenshot**, which is off until ticked (Lexi 72: the picture by
//! choice), so that a note is its text alone unless asked. The line edits as a
//! text box does (Lexi 74): a caret, the arrows and Home and End, Ctrl for a
//! word at a time, Shift to select and Ctrl+A for all, Backspace and Delete, and
//! a paste with Ctrl+V or Shift+Insert, which asks the system for its clipboard
//! on a thread of its own. It has no undo; a newline pasted becomes a space,
//! since a note is one line.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use bevy::camera::RenderTarget;
use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use bevy::window::PrimaryWindow;

use crate::ui::{self, MarketsShow, Tab, UiState, INK, MUTED};
use crate::{clock, Data, MainCam, Orbit, Pick, Picked, Timeline, Toasts, UiFont};

/// The key that opens the line.
pub const KEY: KeyCode = KeyCode::KeyN;

/// Frames the line waits for its picture before it opens without one.
const PICTURE_PATIENCE: u32 = 90;

/// What is known of the game from its start and does not change while it is
/// played: set once, in `main`.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct About {
    /// "Planet 7, under the game's rules, on the new land"
    pub island: String,
    /// how the island was made, in words: "from landfall, no settlers, rain=600, played to 1950"
    pub settings: String,
    /// the command line that makes the same island anew, and the year it began: a note is then
    /// seen on its island without the saved game, all but what was chosen or done by hand in it
    /// (Lexi, 2 December 2026). None for a recorded run.
    pub anew: Option<(String, i32)>,
    /// where the game is kept, in words: "kept in" the session, the autosave
    /// or a file, "read from" a recorded run's file, or "not kept"
    pub kept_in: String,
    /// the folder notes go to; None where a note may not be kept, with why
    pub folder: Result<PathBuf, String>,
}

impl Default for About {
    fn default() -> Self {
        About { island: "a game".into(), settings: "not said".into(), anew: None, kept_in: "kept nowhere said".into(), folder: Err("the game did not say where notes go".into()) }
    }
}

/// The build's commit, as `build.rs` found it.
pub const COMMIT: &str = env!("ISOSTATE_COMMIT");

/// Where she stood when she pressed N: everything of the note but her words
/// and the time it was kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// "a sandbox", "a recorded run"
    pub game: String,
    /// the date on the clock, "March 1791", and the year the map is of
    pub date: String,
    pub map_year: i32,
    /// the point the camera looks at, in map cells, its turn and tilt in
    /// degrees, and how far back it stands, in map cells
    pub at: (f32, f32),
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    /// the town, works or square chosen, in words; None if nothing
    pub chosen: Option<String>,
    /// the side panel open, in words; None if none
    pub panel: Option<String>,
    /// the map view, as `--overlay` takes it ("rent", "price:coal"); None for the plain map
    pub map: Option<String>,
    /// the town whose Making panel is open
    pub making: Option<String>,
    /// at the showcase island: standing there again opens the showcase (Lexi's notes of 5
    /// December 2026 were typed there and said a recorded run of island 1, which it is made as)
    pub showcase: bool,
    /// the season drawn (0 midwinter, 0.5 midsummer), which standing there again holds
    /// (`--season`; Lexi, 16 December 2026), and what set it, in words
    pub season: f32,
    pub season_by: String,
    /// the clock's speed, "running at Brisk", or "stopped"
    pub speed: String,
    /// what lay under the pointer, in words, as `chosen` says it; None if nothing
    pub pointer: Option<String>,
    /// what the view followed (follow.rs), "a train"; None if nothing
    pub following: Option<String>,
    /// the window: its size, full screen or not, the miniature focus, and the frames' cap
    pub window: String,
    /// whether the miniature focus was drawn (T): standing there again leaves it off where it was
    pub tilt: bool,
    /// how the last frames came, from the sitting's log (diagnostics.rs `lately`), and the log's
    /// file; None where this run keeps no log
    pub frames: Option<String>,
    pub log: Option<String>,
}

/// A note as it is written to its file.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub words: String,
    pub place: Place,
    pub about: About,
    /// its name in the folder, without the ending: "2026-11-26-03"
    pub name: String,
    /// its number in the day
    pub number: usize,
    /// when it was kept, "2026-11-26 05:41 UTC"
    pub when: String,
    /// whether a picture is kept with it
    pub picture: bool,
    /// whether one was asked for (the foot's tick, Lexi 72)
    pub asked: bool,
}

impl Note {
    /// The note's text file: her words first, as typed, then a line a thing.
    pub fn text(&self) -> String {
        let p = &self.place;
        let none = |o: &Option<String>| o.clone().unwrap_or_else(|| "none".to_string());
        let camera = format!("--at {:.3},{:.3} --yaw {:.2} --pitch {:.2} --dist {:.3}", p.at.0, p.at.1, p.yaw, p.pitch, p.dist);
        // (and the miniature focus left off where it was off)
        let overlay = format!("{}{}", p.map.as_ref().map(|m| format!(" --overlay {m}")).unwrap_or_default(), if p.tilt { "" } else { " --no-tilt" });
        let view_word = p.map.as_ref().map(|m| format!(",{m}")).unwrap_or_default();
        // the showcase is opened by its own word; the season drawn is held, wherever it was
        let shows = if p.showcase { "--showcase " } else { "" };
        let (opens, season) = (format!("{shows}--season {:.3} ", p.season), format!(",{:.3}", p.season));
        let mut s = String::new();
        s.push_str(&format!("words: {}\n", self.words));
        s.push_str(&format!("kept: {}, the {} note of the day\n", self.when, ordinal(self.number)));
        s.push_str(&format!("island: {}\n", self.about.island));
        s.push_str(&format!("settings: {}\n", self.about.settings));
        s.push_str(&format!("game: {}, {}\n", p.game, self.about.kept_in));
        s.push_str(&format!("clock: {} (the map is of {}), {}\n", p.date, p.map_year, p.speed));
        s.push_str(&format!("season: {:.3}, {}: {}\n", p.season, crate::season_hold::season_word(p.season), p.season_by));
        s.push_str(&format!("camera: looking at {:.3}, {:.3} in map cells, turned {:.2} degrees, tilted {:.2} above the horizon, {:.3} cells back\n", p.at.0, p.at.1, p.yaw, p.pitch, p.dist));
        s.push_str(&format!("chosen: {}\n", none(&p.chosen)));
        s.push_str(&format!("under the pointer: {}\n", none(&p.pointer)));
        s.push_str(&format!("following: {}\n", none(&p.following)));
        s.push_str(&format!("panel: {}\n", none(&p.panel)));
        s.push_str(&format!("map view: {}\n", p.map.clone().unwrap_or_else(|| "plain".to_string())));
        s.push_str(&format!("making panel: {}\n", none(&p.making)));
        s.push_str(&format!("window: {}\n", p.window));
        s.push_str(&format!("frames: {}\n", p.frames.clone().unwrap_or_else(|| "not counted (this run keeps no log)".to_string())));
        s.push_str(&format!("log: {}\n", p.log.as_ref().map_or("none kept in this run".to_string(), |l| format!("{l}, in the logs folder beside the saved games"))));
        s.push_str(&format!("build: {COMMIT}\n"));
        s.push_str(&format!(
            "picture: {}\n",
            match (self.picture, self.asked) {
                (true, _) => format!("{}.png", self.name),
                (false, true) => "none (the renderer gave none in time)".to_string(),
                (false, false) => "none (not asked for)".to_string(),
            }
        ));
        s.push_str(&format!("stand here again: {opens}{camera}{overlay}\n"));
        s.push_str(&format!("as a picture: {shows}--view {}-again.png,{},{:.3},{:.3},{:.2},{:.2},{:.3}{season}{view_word}{}\n", self.name, p.map_year, p.at.0, p.at.1, p.yaw, p.pitch, p.dist, if p.tilt { "" } else { " --no-tilt" }));
        if let Some((anew, y0)) = &self.about.anew {
            // (a year more played than the map is of, and --year to open on it, whichever way
            // the years are counted)
            let years = (p.map_year - y0 + 1).max(0);
            s.push_str(&format!("the same planet anew, without what was chosen or done by hand in this game (only its saved game holds that): {anew} --advance {years} --year {} --season {:.3} {camera}{overlay}\n", p.map_year, p.season));
        }
        s
    }
}

/// Read the words and the camera back from a note's text, as a check that
/// what was kept is enough: (words, at, yaw, pitch, dist).
#[cfg(test)]
pub fn read_back(text: &str) -> Option<(String, (f32, f32), f32, f32, f32)> {
    let words = text.lines().next()?.strip_prefix("words: ")?.to_string();
    let line = text.lines().find_map(|l| l.strip_prefix("stand here again: "))?;
    let line = line.strip_prefix("--showcase ").unwrap_or(line);
    let mut it = line.split_whitespace();
    let (mut at, mut yaw, mut pitch, mut dist) = (None, None, None, None);
    while let Some(opt) = it.next() {
        let v = it.next();
        match opt {
            "--at" => at = v.and_then(|v| v.split_once(',')).and_then(|(x, z)| Some((x.parse().ok()?, z.parse().ok()?))),
            "--yaw" => yaw = v.and_then(|v| v.parse().ok()),
            "--pitch" => pitch = v.and_then(|v| v.parse().ok()),
            "--dist" => dist = v.and_then(|v| v.parse().ok()),
            _ => {}
        }
    }
    Some((words, at?, yaw?, pitch?, dist?))
}

fn ordinal(n: usize) -> String {
    const WORDS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    match WORDS.get(n.wrapping_sub(1)) {
        Some(w) => w.to_string(),
        None => {
            let end = match (n % 10, n % 100) {
                (1, x) if x != 11 => "st",
                (2, x) if x != 12 => "nd",
                (3, x) if x != 13 => "rd",
                _ => "th",
            };
            format!("{n}{end}")
        }
    }
}

/// The day and the time of day of a moment, counted in seconds since 1970,
/// in Greenwich time: ("2026-11-26", "05:41").
pub fn day_and_time(secs: u64) -> (String, String) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // the civil calendar from a count of days (H. Hinnant's days_from_civil, turned round)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    (format!("{y:04}-{m:02}-{d:02}"), format!("{:02}:{:02}", rem / 3_600, rem % 3_600 / 60))
}

/// The notes of `day` in `folder`, by number, oldest first: (number, path of the text).
pub fn of_the_day(folder: &Path, day: &str) -> Vec<(usize, PathBuf)> {
    let mut found: Vec<(usize, PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let n = name.strip_prefix(day)?.strip_prefix('-')?.strip_suffix(".txt")?.parse::<usize>().ok()?;
            Some((n, e.path()))
        })
        .collect();
    found.sort();
    found
}

/// The name the next note of `day` takes, and its number: one past the highest of the day.
pub fn next_name(folder: &Path, day: &str) -> (String, usize) {
    let n = of_the_day(folder, day).last().map_or(0, |(n, _)| *n) + 1;
    (format!("{day}-{n:02}"), n)
}

/// Write a note's text, and say what was written. The picture is written apart, off the main thread.
pub fn write(folder: &Path, note: &Note) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("cannot make {}: {}", folder.display(), crate::saves::plainly(&e)))?;
    let path = folder.join(format!("{}.txt", note.name));
    std::fs::write(&path, note.text()).map_err(|e| format!("cannot write {}: {}", path.display(), crate::saves::plainly(&e)))?;
    Ok(path)
}

/// Pictures still being written, which a scripted run waits for before it stops.
static WRITING: AtomicUsize = AtomicUsize::new(0);

/// Whether a note's picture is still being written.
pub fn writing() -> bool {
    WRITING.load(Ordering::Relaxed) > 0
}

fn write_picture(image: Image, path: PathBuf) {
    WRITING.fetch_add(1, Ordering::Relaxed);
    std::thread::spawn(move || {
        let said = match image.try_into_dynamic() {
            Ok(d) => d.to_rgb8().save(&path).map_err(|e| e.to_string()),
            Err(e) => Err(format!("{e:?}")),
        };
        if let Err(e) = said {
            eprintln!("note: the picture {} could not be written: {e}", path.display());
        }
        WRITING.fetch_sub(1, Ordering::Relaxed);
    });
}

// ------------------------------------------------------------------ the line

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    #[default]
    Shut,
    /// N was pressed and the picture is on its way: the line is not drawn yet
    Taking(u32),
    Open,
}

#[derive(Resource, Default)]
pub struct NoteLine {
    stage: Stage,
    /// what has been typed
    pub words: String,
    place: Option<Place>,
    shot: Arc<Mutex<Option<Image>>>,
    /// the clock was running when the line opened
    was_playing: bool,
    ctrl: bool,
    shift: bool,
    /// a picture of the screen is kept with the note (Lexi 72, 79): off until ticked, and as it
    /// was left for the next note
    pub with_picture: bool,
    /// the notes already kept with this build, while their list is open (Lexi 79), and the
    /// folder they are kept in, which a click opens (Lexi 91)
    listed: Option<(Vec<String>, Option<PathBuf>)>,
    /// Enter (true) or Escape (false) was pressed: the note is kept or dropped once the text box
    /// has taken every key before it (`finish_line`)
    finish: Option<bool>,
    /// a paste asked of the system's clipboard, and what it gave once it has come
    paste: Option<Arc<Mutex<Option<String>>>>,
    /// raised whenever what the line shows changes
    version: u64,
    /// the last note kept in this window: its text's path
    pub last: Option<PathBuf>,
    /// what the card says once Enter is pressed, when, and the words it was said of
    told: Option<(String, f32, String)>,
    /// the words as they stood before each edit, the last at the end (Ctrl+Z takes it back),
    /// and those taken back (Ctrl+Y, or Ctrl+Shift+Z, puts them again)
    undo: Vec<String>,
    redo: Vec<String>,
    /// the kind of the last edit and when: letters typed one after another are one edit to take
    /// back, as are letters taken back one after another, until a pause of `UNDO_PAUSE`
    last_edit: Option<(EditKind, f32)>,
}

/// What an edit of the note's words was, for what one Ctrl+Z takes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    /// a letter typed (a space ends a word: the next letter begins a new edit)
    Typed,
    /// a letter taken back, either way
    Erased,
    /// a paste, a word taken back, or what replaced a selection: an edit of its own
    Other,
}

/// How long a pause ends one edit for Ctrl+Z and begins the next, in seconds.
pub const UNDO_PAUSE: f32 = 1.0;

/// The kind of an edit that changes the words, or None for one that only moves the caret or
/// the selection.
pub fn edit_kind(e: &TextEdit) -> Option<EditKind> {
    match e {
        TextEdit::Insert(t) if t.chars().count() == 1 && !t.contains(' ') => Some(EditKind::Typed),
        TextEdit::Backspace | TextEdit::Delete => Some(EditKind::Erased),
        TextEdit::Insert(_) | TextEdit::BackspaceWord | TextEdit::DeleteWord => Some(EditKind::Other),
        _ => None,
    }
}

/// Whether an edit of `kind` at `now` begins a new step to take back, after the last edit
/// (`last`, its kind and when).
pub fn new_step(last: Option<(EditKind, f32)>, kind: EditKind, now: f32) -> bool {
    match last {
        Some((k, at)) => k != kind || kind == EditKind::Other || now - at > UNDO_PAUSE,
        None => true,
    }
}

/// The text box's edit for a key (Lexi 94: "Make the notes a proper textbox"), with Ctrl (or
/// Command on a Mac) and Shift as they are held: the arrows, Up and Down between the lines as
/// laid, Home and End, Ctrl for a word at a time or the whole text, Shift to select, Ctrl+A for
/// all, Backspace and Delete. None for a key that is not an edit.
pub fn edit_for(key: &Key, ctrl: bool, shift: bool) -> Option<TextEdit> {
    Some(match key {
        Key::Backspace if ctrl => TextEdit::BackspaceWord,
        Key::Backspace => TextEdit::Backspace,
        Key::Delete if ctrl => TextEdit::DeleteWord,
        Key::Delete => TextEdit::Delete,
        Key::ArrowLeft if ctrl => TextEdit::WordLeft(shift),
        Key::ArrowLeft => TextEdit::Left(shift),
        Key::ArrowRight if ctrl => TextEdit::WordRight(shift),
        Key::ArrowRight => TextEdit::Right(shift),
        Key::ArrowUp => TextEdit::Up(shift),
        Key::ArrowDown => TextEdit::Down(shift),
        Key::Home if ctrl => TextEdit::TextStart(shift),
        Key::Home => TextEdit::LineStart(shift),
        Key::End if ctrl => TextEdit::TextEnd(shift),
        Key::End => TextEdit::LineEnd(shift),
        Key::Character(c) if ctrl && c.eq_ignore_ascii_case("a") => TextEdit::SelectAll,
        _ => return None,
    })
}

impl NoteLine {
    /// The line is open, or opening: the keyboard is its.
    pub fn open(&self) -> bool {
        !matches!(self.stage, Stage::Shut)
    }

    /// For a script's print: whether it is open, and what is typed.
    pub fn said(&self) -> String {
        match self.stage {
            Stage::Shut => "shut".to_string(),
            Stage::Taking(_) => format!("opening, its picture on its way, typed \"{}\"", self.words),
            Stage::Open => format!("open, typed \"{}\"", self.words),
        }
    }
}

#[derive(Component)]
struct LineRoot;
/// The text box the note is typed in.
#[derive(Component)]
pub struct LineWords;
#[derive(Component)]
struct LineDate;
#[derive(Component)]
struct LineFoot;
#[derive(Component)]
struct LineCard;
/// The card's top right: the notes already kept with this build.
#[derive(Component)]
struct ListButton;
/// Their list, under the line while it is open.
#[derive(Component)]
struct LineList;
/// The foot's tick box: a picture of the screen with the note, or its text alone.
#[derive(Component)]
struct PictureBox;
/// The tick in it.
#[derive(Component)]
struct PictureTick;
/// The card's foot row.
#[derive(Component)]
struct LineTools;
/// The folder the notes are kept in, under their list: a click opens it (Lexi 91).
#[derive(Component)]
struct LinePath;

/// How long the card stays up after Enter, saying the note is kept, in seconds.
const TOLD_FOR: f32 = 4.0;
/// How long the small card saying a note is kept stays, in seconds (Lexi 75).
const KEPT_FOR: f32 = 1.5;
/// What the small card says when a note is kept (Lexi 90: "Noted!", "a little under twice as
/// large" as the headline).
const KEPT: &str = "Noted!";
const KEPT_SIZE: f32 = 26.0;
const HEAD_SIZE: f32 = 14.5;
/// The card's headline (Lexi 79).
const HEAD: &str = "Gameplay note:";
/// The most notes of this build its list shows.
const LISTED: usize = 10;

/// The notes kept with the build in `commit` in `folder`, the newest first: each its name and
/// its words, read from its text.
pub fn of_the_build(folder: &Path, commit: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().strip_suffix(".txt")?.to_string();
            let text = std::fs::read_to_string(e.path()).ok()?;
            let words = text.lines().find_map(|l| l.strip_prefix("words: "))?.to_string();
            (text.lines().find_map(|l| l.strip_prefix("build: "))? == commit).then_some((name, words))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found
}

/// The list's lines: the notes of this build, at most `LISTED`; and the folder they are all in.
fn list_lines(folder: &Result<PathBuf, String>) -> (Vec<String>, Option<PathBuf>) {
    let Ok(folder) = folder else {
        return (vec!["No notes are kept from this game.".to_string()], None);
    };
    let notes = of_the_build(folder, COMMIT);
    let mut out: Vec<String> = notes.iter().take(LISTED).map(|(name, words)| format!("{name}  {words}")).collect();
    if notes.is_empty() {
        out.push("None yet from this build.".to_string());
    } else if notes.len() > LISTED {
        out.push(format!("and {} older", notes.len() - LISTED));
    }
    (out, Some(folder.clone()))
}

/// What a note says of where she stands.
#[derive(SystemParam)]
pub struct Where<'w, 's> {
    data: Res<'w, Data>,
    orbit: Res<'w, Orbit>,
    picked: Res<'w, Picked>,
    ui: Res<'w, UiState>,
    overlay: Res<'w, crate::overlay::MapOverlay>,
    flow: Option<Res<'w, crate::town_flow::Flow>>,
    sandbox: Option<Res<'w, crate::sandbox::Sandbox>>,
    live: Option<Res<'w, crate::live::Live>>,
    showcase: Option<Res<'w, crate::showcase::stage::Showcase>>,
    /// the date as the bar across the top shows it
    date: Query<'w, 's, &'static Text, With<ui::DateText>>,
    seen: Seen<'w, 's>,
}

/// What a note says of how the island was drawn and the window it was in.
#[derive(SystemParam)]
pub struct Seen<'w, 's> {
    clock: Option<Res<'w, crate::SeasonClock>>,
    mats: Option<Res<'w, crate::SeasonMats>>,
    hold: Option<Res<'w, crate::season_hold::SeasonHold>>,
    data: Option<Res<'w, crate::Data>>,
    hovered: Option<Res<'w, crate::cursor::Hovered>>,
    following: Option<Res<'w, crate::follow::Following>>,
    tilt: Option<Res<'w, crate::Tilt>>,
    pace: Option<Res<'w, crate::pace::Pace>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl Where<'_, '_> {
    fn place(&self, tl: &Timeline) -> Place {
        let r = &self.data.r;
        let game = if self.showcase.is_some() {
            "the showcase island"
        } else if self.sandbox.is_some() || self.live.is_some() {
            "a sandbox"
        } else {
            "a recorded run"
        };
        let latest = self.data.latest();
        let k = tl.built.unwrap_or(latest).min(latest);
        // the date as she sees it on the bar (a month, or a year alone on a turn gone by)
        let date = self.date.iter().next().map(|t| t.0.trim().to_string()).filter(|d| !d.is_empty()).unwrap_or_else(|| clock::month_year(clock::date(r.y0, tl.t)));
        let say = |p: Pick| match p {
            Pick::Town(t) => format!("the town of {}", r.header.towns.get(t).map_or("?", |t| t.name.as_str())),
            Pick::Firm(f) => match r.header.firms.get(f) {
                Some(firm) => format!("the works {}, about {} km east and {} km south of the north-west corner", firm.name, (firm.cell % r.w) * 2 + 1, (firm.cell / r.w) * 2 + 1),
                None => "a works".to_string(),
            },
            Pick::Pit { cell, class } => format!("the {} about {} km east and {} km south of the north-west corner", crate::DISP_NAMES[class as usize % 12], (cell % r.w) * 2 + 1, (cell / r.w) * 2 + 1),
            Pick::Place { x, z, .. } => format!("the spot at {x:.2}, {z:.2} on the map, {:.1} km east and {:.1} km south of the north-west corner", x * 2.0, z * 2.0),
        };
        let chosen = self.picked.what.map(say);
        let pointer = self.seen.hovered.as_ref().and_then(|h| h.0).map(say);
        // what was clicked at the showcase's fair, by its label, or the plant or the animal of a
        // real place, by its name
        let chosen = chosen.or_else(|| {
            let show = self.showcase.as_ref()?;
            if let Some((_, w)) = &show.named {
                return Some(format!("the {} (at the showcase)", w.name.to_lowercase()));
            }
            let (b, i) = show.selected?;
            Some(format!("{} (at the showcase)", show.fair.blocks.get(b)?.slots.get(i)?.label))
        });
        let panel = self.ui.tab.map(|t| {
            let name = t.label(self.ui.markets);
            match t {
                Tab::Markets => format!(
                    "{name}, {}{}",
                    match self.ui.markets {
                        MarketsShow::Prices => "the goods",
                        MarketsShow::Island => "the region",
                        MarketsShow::Work => "work",
                    },
                    self.ui.good.and_then(|g| r.goods.labels.get(g)).map(|g| format!(", {g} open")).unwrap_or_default()
                ),
                _ => name.to_string(),
            }
        });
        let map = self.overlay.word(r);
        let making = self.flow.as_ref().and_then(|f| f.town()).and_then(|t| r.header.towns.get(t)).map(|t| t.name.clone());
        let o = &self.orbit;
        let seen = &self.seen;
        // the season drawn, and what set it (main.rs `season_phase`, season_hold.rs)
        let forced = seen.mats.as_ref().and_then(|m| m.forced);
        let (season, season_by) = match (&self.showcase, forced) {
            (Some(show), _) => (show.season, "the showcase's, as its card sets it"),
            (None, Some(f)) if seen.hold.as_ref().is_some_and(|h| h.on) => (f, "held by hand, on the help card's slider"),
            (None, Some(f)) => (f, "held"),
            (None, None) => match &seen.clock {
                Some(c) => (crate::season_phase(c, None), if c.follows { "the clock's date's" } else { "its own round (the clock shows no month, or goes too fast for the season to follow it)" }),
                None => (0.55, "high summer, as a run opens"),
            },
        };
        // (the season of the region's own year, as `--season` takes it: the date drawn is the one it
        // falls on, region_year.rs; the showcase's is the island's)
        let season = match (&self.showcase, &seen.data) {
            (None, Some(d)) => crate::region_year::of(&d.r).season_of(season),
            _ => season,
        };
        let speed = if tl.playing { format!("running at {}", clock::speed_said(tl.speed)) } else { "stopped".to_string() };
        let following = seen.following.as_ref().and_then(|f| f.what()).map(|k| format!("{} {}", if k == crate::follow::Kind::Animal { "an" } else { "a" }, k.word()));
        let tilt = seen.tilt.as_ref().is_some_and(|t| t.0);
        let cap = match seen.pace.as_ref().map(|p| p.cap) {
            Some(crate::pace::Cap::Screen) => "as many frames as the screen takes".to_string(),
            None => "frames not held".to_string(),
            Some(c) => format!("at most {} frames a second", c.word()),
        };
        let focus = if tilt { "on" } else { "off" };
        let window = match seen.window.single() {
            Ok(w) => format!("{}, miniature focus {focus}, {cap}", crate::diagnostics::window_said(w)),
            Err(_) => format!("none (a run with no window), miniature focus {focus}, {cap}"),
        };
        Place {
            game: game.to_string(),
            date,
            map_year: r.y0 + k as i32,
            at: (o.target.x, o.target.z),
            yaw: o.yaw.to_degrees(),
            pitch: o.tilt().to_degrees(),
            dist: o.dist,
            chosen,
            panel,
            map,
            making,
            showcase: self.showcase.is_some(),
            season,
            season_by: season_by.to_string(),
            speed,
            pointer,
            following,
            window,
            tilt,
            frames: crate::diagnostics::lately(),
            log: crate::diagnostics::file_name(),
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<NoteLine>()
        .add_systems(PostStartup, setup_line)
        // after the keyboard has been read (and a script has pressed its keys), before anything else looks at it
        .init_resource::<InputFocus>()
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(bevy::ui::UiSystems::Focus))
        .add_systems(Update, (line_buttons, line_pointer, draw_line, line_grows).chain())
        // a note is kept or dropped once the text box has taken every key typed before Enter
        .add_systems(PostUpdate, finish_line.after(bevy::text::EditableTextSystems));
}

#[allow(deprecated)]
fn setup_line(mut commands: Commands, font: Res<UiFont>) {
    let f = &font.0;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(84.0), justify_content: JustifyContent::Center, ..default() },
            GlobalZIndex(40),
            Visibility::Hidden,
            LineRoot,
        ))
        .with_children(|wrap| {
            wrap.spawn(ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(660.0), padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)), row_gap: Val::Px(6.0), border: UiRect::left(Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }))
                // (a click on the card is the card's, not the map's)
                .insert((GlobalZIndex(40), BorderColor::all(NOTE_INK), LineCard, Interaction::default(), bevy::ui::FocusPolicy::Block))
                .with_children(|c| {
                    // the headline, and the notes already kept with this build
                    c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|row| {
                        row.spawn((ui::text(f, HEAD, 14.5, NOTE_INK), LineDate));
                        ui::small_button(row, f, "Notes from this build", ListButton);
                    });
                    // the words: a text box of Bevy's own, which lays them on as many lines as they
                    // take, with its caret and selection drawn over them (Lexi 94); the keys come to
                    // it from `keys`, and a click or a drag from `line_pointer`
                    let tf = TextFont { font: f.clone().into(), font_size: FontSize::Px(19.0), ..default() };
                    c.spawn((
                        EditableText { visible_lines: Some(1.0), allow_newlines: false, cursor_width: 0.12, ..EditableText::new("") },
                        tf,
                        TextColor(INK),
                        TextCursorStyle { color: NOTE_INK, selection_color: NOTE_INK.with_alpha(0.28), unfocused_selection_color: NOTE_INK.with_alpha(0.15), selected_text_color: None, selection_radius: 0.15 },
                        Node { width: Val::Percent(100.0), ..default() },
                        // (its height comes from the lines it shows: `line_grows`)
                        bevy::ui::ContentSize::default(),
                        LineWords,
                    ));
                    // what became of a note that was not kept, after Enter
                    c.spawn((ui::text(f, "", 12.5, MUTED), LineFoot));
                    // the notes of this build, while their list is open, and the folder they are in
                    c.spawn((ui::text(f, "", 12.5, INK), LineList, Node { display: Display::None, ..default() }));
                    c.spawn((ui::text(f, "", 12.5, NOTE_INK), LinePath, Node { display: Display::None, ..default() }, Interaction::default(), bevy::ui::FocusPolicy::Block, ui::Hoverable));
                    // and at the foot on the right: a picture of the screen, or the text alone
                    c.spawn((Node { justify_content: JustifyContent::End, ..default() }, LineTools)).with_children(|row| {
                        row.spawn((
                            Node { align_items: AlignItems::Center, column_gap: Val::Px(7.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
                            Interaction::default(),
                            bevy::ui::FocusPolicy::Block,
                            ui::Hoverable,
                            PictureBox,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node { width: Val::Px(15.0), height: Val::Px(15.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(3.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                                BorderColor::all(NOTE_INK),
                            ))
                            .with_children(|t| {
                                t.spawn((Node { width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(NOTE_INK), Visibility::Hidden, PictureTick));
                            });
                            b.spawn(ui::text(f, "Include a screenshot (Tab)", 13.0, INK));
                        });
                    });
                });
        });
}

/// The ink of a note: a deep green, apart from the hand's blue-black and the news's colours.
pub const NOTE_INK: Color = Color::srgb(0.20, 0.42, 0.36);

/// The line while it is open, with its caret and its selection lit; and for a
/// moment after Enter a small card where it stood saying the note is kept
/// (Lexi 75: "better with a small pop-up just saying 'Sent!' or similar where
/// the window was"), or for longer why it was not, since a toast can stand under
/// a panel or the tray, or be hidden by the News panel.
#[allow(clippy::type_complexity)]
fn draw_line(
    line: Res<NoteLine>,
    time: Res<Time>,
    mut root: Query<&mut Visibility, With<LineRoot>>,
    mut texts: ParamSet<(Query<&mut Text, With<LineDate>>, Query<&mut Text, With<LineFoot>>, Query<&mut Text, With<LinePath>>, Query<&mut Text, With<LineList>>)>,
    mut nodes: ParamSet<(Query<&mut Node, With<LineCard>>, Query<&mut Node, With<LineWords>>, Query<&mut Node, With<LineFoot>>, Query<&mut Node, With<LineList>>, Query<&mut Node, With<LineTools>>, Query<&mut Node, With<ListButton>>, Query<&mut Node, With<LinePath>>)>,
    mut head_font: Query<&mut TextFont, With<LineDate>>,
    mut tick: Query<&mut Visibility, (With<PictureTick>, Without<LineRoot>)>,
    mut drawn: Local<Option<(u64, bool)>>,
) {
    let now = time.elapsed_secs();
    let told = line.told.as_ref().filter(|(said, at, _)| now - at < if said == KEPT { KEPT_FOR } else { TOLD_FOR });
    let state = (line.version, told.is_some());
    if *drawn == Some(state) {
        return;
    }
    *drawn = Some(state);
    let open = line.stage == Stage::Open;
    let want = if open || told.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut root {
        v.set_if_neq(want);
    }
    let kept = !open && told.is_some_and(|(said, _, _)| said == KEPT);
    let (head, foot) = match (open, told) {
        (false, Some((said, _, _))) if said == KEPT => (KEPT.to_string(), String::new()),
        // a note not kept: why, with its words
        (false, Some((said, _, words))) if !words.is_empty() => (HEAD.to_string(), format!("{said} It said: {words}")),
        (false, Some((said, _, _))) => (HEAD.to_string(), said.clone()),
        _ => (HEAD.to_string(), String::new()),
    };
    for mut font in &mut head_font {
        let size = FontSize::Px(if kept { KEPT_SIZE } else { HEAD_SIZE });
        if font.font_size != size {
            font.font_size = size;
        }
    }
    let listed = line.listed.as_ref().filter(|_| open);
    for mut t in &mut texts.p3() {
        t.0 = listed.map_or(String::new(), |l| l.0.join("\n"));
    }
    let path = listed.and_then(|l| l.1.as_ref());
    for mut t in &mut texts.p2() {
        t.0 = path.map_or(String::new(), |p| format!("Open the folder all notes are kept in: {}", p.display()));
    }
    for mut v in &mut tick {
        v.set_if_neq(if line.with_picture { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut t in &mut texts.p0() {
        t.0 = head.clone();
    }
    for mut t in &mut texts.p1() {
        t.0 = foot.clone();
    }
    // kept: only its word, on a card as small as it
    for mut n in &mut nodes.p0() {
        n.width = if kept { Val::Auto } else { Val::Px(660.0) };
    }
    // the text box is the open line's
    for mut n in &mut nodes.p1() {
        n.display = if open { Display::Flex } else { Display::None };
    }
    for mut n in &mut nodes.p2() {
        n.display = if kept || foot.is_empty() { Display::None } else { Display::Flex };
    }
    for mut n in &mut nodes.p3() {
        n.display = if listed.is_some() { Display::Flex } else { Display::None };
    }
    // the tools are the open line's
    for mut n in &mut nodes.p4() {
        n.display = if open { Display::Flex } else { Display::None };
    }
    for mut n in &mut nodes.p5() {
        n.display = if open { Display::Flex } else { Display::None };
    }
    for mut n in &mut nodes.p6() {
        n.display = if path.is_some() { Display::Flex } else { Display::None };
    }
}

/// The card's two buttons: the notes of this build listed (and put away), and the picture
/// ticked or not.
#[allow(deprecated)]
fn line_buttons(mut line: ResMut<NoteLine>, list: Query<&Interaction, (Changed<Interaction>, With<ListButton>)>, tick: Query<&Interaction, (Changed<Interaction>, With<PictureBox>)>, path: Query<&Interaction, (Changed<Interaction>, With<LinePath>)>, about: Option<Res<About>>) {
    if line.stage != Stage::Open {
        return;
    }
    // the folder the notes are in, opened in the system's own window (Lexi 91)
    if path.iter().any(|i| *i == Interaction::Pressed) {
        if let Some(dir) = line.listed.as_ref().and_then(|l| l.1.clone()) {
            if let Err(e) = crate::start_page::open_folder(&dir) {
                eprintln!("note: the folder {} could not be opened: {e}", dir.display());
            }
        }
    }
    if list.iter().any(|i| *i == Interaction::Pressed) {
        line.listed = match line.listed {
            Some(_) => None,
            None => Some(list_lines(&about.as_ref().map_or(Err(String::new()), |a| a.folder.clone()))),
        };
        line.version += 1;
    }
    if tick.iter().any(|i| *i == Interaction::Pressed) {
        line.with_picture = !line.with_picture;
        line.version += 1;
    }
}

/// The keys while the line is open, and N to open it.
#[allow(clippy::too_many_arguments)]
pub fn keys(
    mut commands: Commands,
    mut line: ResMut<NoteLine>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    mut tl: ResMut<Timeline>,
    cards: Res<crate::game::CardOpen>,
    at: Where,
    cams: Query<&RenderTarget, With<MainCam>>,
    mut boxes: Query<(Entity, &mut EditableText), With<LineWords>>,
    mut focus: ResMut<InputFocus>,
    time: Res<Time>,
) {
    let line = &mut *line;
    if line.stage == Stage::Shut {
        // what was typed while the line was shut is the game's, N's own letter among it
        typed.clear();
        // (Command too on a Mac, where it does what Control does elsewhere)
        let command = cfg!(target_os = "macos") && keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
        if cards.0 || !keys.just_pressed(KEY) || command || keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight) || keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight) {
            return;
        }
        line.place = Some(at.place(&tl));
        line.words.clear();
        line.told = None;
        line.finish = None;
        (line.undo, line.redo, line.last_edit) = (Vec::new(), Vec::new(), None);
        // the text box emptied, and the keyboard's
        for (e, mut text) in &mut boxes {
            text.clear();
            focus.set(e, FocusCause::Navigated);
        }
        line.was_playing = tl.playing;
        tl.playing = false;
        // the picture of the screen as it stands, before the line is drawn over it
        let slot = Arc::new(Mutex::new(None));
        line.shot = slot.clone();
        let shot = match cams.iter().next() {
            Some(RenderTarget::Image(target)) => Screenshot::image(target.handle.clone()),
            _ => Screenshot::primary_window(),
        };
        commands.spawn(shot).observe(move |got: On<ScreenshotCaptured>| {
            if let Ok(mut s) = slot.lock() {
                *s = Some(got.image.clone());
            }
        });
        line.stage = Stage::Taking(0);
        line.version += 1;
        line.ctrl = false;
        line.shift = false;
        line.listed = None;
        keys.reset_all();
        return;
    }
    // the clock stays stopped while the line is open (a click on a speed would start it)
    tl.playing = false;
    if let Stage::Taking(n) = line.stage {
        let come = line.shot.lock().is_ok_and(|s| s.is_some());
        line.stage = if come || n >= PICTURE_PATIENCE { Stage::Open } else { Stage::Taking(n + 1) };
        if line.stage == Stage::Open {
            line.version += 1;
        }
    }
    if line.finish.is_some() {
        keys.reset_all();
        return;
    }
    let (mut enter, mut escape) = (false, false);
    let (mut enter_msg, mut escape_msg, mut back_msg) = (false, false, false);
    let mut paste = false;
    // Ctrl+Z takes the last edit back, Ctrl+Y or Ctrl+Shift+Z puts it again (false and true)
    let mut back: Option<bool> = None;
    let mut edits: Vec<TextEdit> = Vec::new();
    // the keys a message came for, so that a script's press of the same is not taken twice
    let mut came: Vec<KeyCode> = Vec::new();
    for ev in typed.read() {
        let down = ev.state == ButtonState::Pressed;
        if down {
            came.push(ev.key_code);
        }
        match ev.key_code {
            KeyCode::ControlLeft | KeyCode::ControlRight => line.ctrl = down,
            // on a Mac, Command does what Control does elsewhere: Command-V pastes
            KeyCode::SuperLeft | KeyCode::SuperRight if cfg!(target_os = "macos") => line.ctrl = down,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => line.shift = down,
            _ => {}
        }
        if !down {
            continue;
        }
        match &ev.logical_key {
            Key::Enter => (enter, enter_msg) = (true, true),
            // Escape closes the whole card, its list of notes open or not (Lexi 89)
            Key::Escape => (escape, escape_msg) = (true, true),
            // Tab ticks the picture, or takes the tick off
            Key::Tab => {
                line.with_picture = !line.with_picture;
                line.version += 1;
            }
            Key::Insert if line.shift => paste = true,
            Key::Character(c) if line.ctrl && c.eq_ignore_ascii_case("v") => paste = true,
            Key::Character(c) if line.ctrl && c.eq_ignore_ascii_case("z") => back = Some(line.shift),
            Key::Character(c) if line.ctrl && c.eq_ignore_ascii_case("y") => back = Some(true),
            k => match edit_for(k, line.ctrl, line.shift) {
                Some(edit) => {
                    back_msg |= matches!(k, Key::Backspace);
                    edits.push(edit);
                }
                None if line.ctrl => {}
                None => {
                    if let Some(t) = &ev.text {
                        let t: String = t.chars().filter(|c| !c.is_control()).collect();
                        if !t.is_empty() {
                            edits.push(TextEdit::Insert(t.into()));
                        }
                    }
                }
            },
        }
    }
    // a script presses keys without the keyboard's messages
    enter |= !enter_msg && keys.just_pressed(KeyCode::Enter);
    escape |= !escape_msg && keys.just_pressed(KeyCode::Escape);
    if !back_msg && keys.just_pressed(KeyCode::Backspace) {
        edits.push(TextEdit::Backspace);
    }
    // and the caret's keys, Delete and Ctrl+Z, which a script presses as keys alone too
    let (ctrl, shift) = (line.ctrl || keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]), line.shift || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    for (code, key) in [(KeyCode::ArrowLeft, Key::ArrowLeft), (KeyCode::ArrowRight, Key::ArrowRight), (KeyCode::Home, Key::Home), (KeyCode::End, Key::End), (KeyCode::Delete, Key::Delete)] {
        if keys.just_pressed(code) && !came.contains(&code) {
            edits.extend(edit_for(&key, ctrl, shift));
        }
    }
    if ctrl && back.is_none() && keys.just_pressed(KeyCode::KeyZ) && !came.contains(&KeyCode::KeyZ) {
        back = Some(shift);
    }
    if ctrl && back.is_none() && keys.just_pressed(KeyCode::KeyY) && !came.contains(&KeyCode::KeyY) {
        back = Some(true);
    }
    if paste {
        line.paste = Some(ask_clipboard());
    }
    let pasted = line.paste.as_ref().and_then(|slot| slot.lock().ok().and_then(|mut s| s.take()));
    if let Some(text) = pasted {
        edits.push(TextEdit::Insert(one_line(&text).into()));
        line.paste = None;
    }
    let now = time.elapsed_secs();
    for (_, mut text) in &mut boxes {
        let words = text.value().to_string();
        // Ctrl+Z: the words as they stood before the last edit, the caret at their end; the keys
        // typed with it in the same frame go with it
        if let Some(again) = back {
            let (from, to) = if again { (&mut line.redo, &mut line.undo) } else { (&mut line.undo, &mut line.redo) };
            if let Some(was) = from.pop() {
                to.push(words);
                text.clear();
                text.queue_edit(TextEdit::Insert(was.into()));
                text.queue_edit(TextEdit::TextEnd(false));
            }
            line.last_edit = None;
            edits.clear();
            continue;
        }
        // an edit that changes the words begins a step to take back, or carries on the last
        if let Some(kind) = edits.iter().find_map(edit_kind) {
            if new_step(line.last_edit, kind, now) && line.undo.last() != Some(&words) {
                line.undo.push(words);
                line.redo.clear();
            }
            line.last_edit = Some((kind, now));
        }
        for e in edits.drain(..) {
            text.queue_edit(e);
        }
    }
    keys.reset_all();
    if enter || escape {
        line.finish = Some(enter);
    }
}

/// A click in the text box puts the caret there, a second soon after selects the word, Shift
/// with a click selects to there, and a drag selects what it passes over (Lexi 94).
#[allow(clippy::too_many_arguments)]
fn line_pointer(
    line: Res<NoteLine>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut boxes: Query<(&mut EditableText, &ComputedNode, &bevy::ui::UiGlobalTransform), With<LineWords>>,
    time: Res<Time>,
    mut last_click: Local<f32>,
    mut dragging: Local<bool>,
) {
    if line.stage != Stage::Open {
        *dragging = false;
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else { return };
    let Ok((mut text, node, at)) = boxes.single_mut() else { return };
    // the pointer in the box's own pixels, from its top left
    let size = node.size();
    let local = cursor * window.scale_factor() - (at.translation - 0.5 * size);
    let inside = local.x >= 0.0 && local.y >= 0.0 && local.x <= size.x && local.y <= size.y;
    if buttons.just_pressed(MouseButton::Left) && inside {
        let now = time.elapsed_secs();
        let edit = if now - *last_click < 0.35 {
            TextEdit::SelectWordAtPoint(local)
        } else if line.shift {
            TextEdit::ShiftClickExtension(local)
        } else {
            TextEdit::MoveToPoint(local)
        };
        text.queue_edit(edit);
        *last_click = now;
        *dragging = true;
    } else if *dragging && buttons.pressed(MouseButton::Left) {
        text.queue_edit(TextEdit::ExtendSelectionToPoint(local));
    }
    if !buttons.pressed(MouseButton::Left) {
        *dragging = false;
    }
}

/// The most lines the text box grows to before what is typed scrolls in it.
const MOST_LINES: f32 = 4.0;

/// The text box as tall as the lines its words are laid on, from one to `MOST_LINES`.
fn line_grows(mut boxes: Query<&mut EditableText, With<LineWords>>) {
    for mut text in &mut boxes {
        let Some(lines) = text.editor().try_layout().map(|l| l.len().max(1) as f32) else { continue };
        let want = Some(lines.clamp(1.0, MOST_LINES));
        if text.visible_lines != want {
            text.visible_lines = want;
        }
    }
}

/// The note kept, or dropped, once Enter or Escape has been pressed and the text box has taken
/// every key before it; and, while the line is open, what is typed so far, for a script's print.
#[allow(clippy::too_many_arguments)]
fn finish_line(
    mut line: ResMut<NoteLine>,
    mut boxes: Query<&mut EditableText, With<LineWords>>,
    mut focus: ResMut<InputFocus>,
    mut tl: ResMut<Timeline>,
    at: Where,
    about: Option<Res<About>>,
    mut toasts: ResMut<Toasts>,
    time: Res<Time>,
) {
    if line.stage == Stage::Shut {
        return;
    }
    let typed = boxes.iter().next().map(|t| t.value().to_string()).unwrap_or_default();
    if line.words != typed {
        line.words = typed;
    }
    let Some(enter) = line.finish.take() else { return };
    let line = &mut *line;
    let escape = !enter;
    let now = time.elapsed_secs();
    let when = line.place.as_ref().map_or(String::new(), |p| p.date.clone());
    if enter && !line.words.trim().is_empty() {
        let about = about.map(|a| a.clone()).unwrap_or_default();
        // the picture taken as N was pressed is kept only if it was asked for
        let picture = line.shot.lock().ok().and_then(|mut s| s.take()).filter(|_| line.with_picture);
        let asked = line.with_picture;
        match about.folder.clone() {
            Ok(folder) => {
                let (day, time_of_day) = day_and_time(crate::saves::now());
                let (name, number) = next_name(&folder, &day);
                let note = Note { words: line.words.clone(), place: line.place.clone().unwrap_or_else(|| at.place(&tl)), about, name: name.clone(), number, when: format!("{day} {time_of_day} UTC"), picture: picture.is_some(), asked };
                match write(&folder, &note) {
                    Ok(path) => {
                        if let Some(img) = picture {
                            write_picture(img, folder.join(format!("{name}.png")));
                        }
                        println!("note: kept {} ({} words)", path.display(), note.words.split_whitespace().count());
                        line.last = Some(path);
                        // a small "Noted!" where the line stood, and no toast as well (Lexi 75, 90)
                        println!("note: the {} note today{}", ordinal(number), if note.picture { ", with a picture of the screen" } else { "" });
                        line.told = Some((KEPT.to_string(), now, line.words.clone()));
                    }
                    Err(why) => {
                        eprintln!("note: not kept: {why}");
                        let said = format!("The note could not be kept: {why}");
                        toasts.say("orders_refused", &said, &when, now);
                        line.told = Some((said, now, line.words.clone()));
                    }
                }
            }
            Err(why) => {
                println!("note: not kept: {why}");
                let said = format!("The note is not kept: {why}");
                toasts.say("orders_refused", &said, &when, now);
                line.told = Some((said, now, line.words.clone()));
            }
        }
    } else if enter {
        line.told = Some(("Nothing was typed, so nothing was kept.".to_string(), now, String::new()));
    } else if escape {
        println!("note: dropped");
    }
    line.stage = Stage::Shut;
    line.words.clear();
    for mut text in &mut boxes {
        text.clear();
    }
    focus.clear();
    line.paste = None;
    line.listed = None;
    line.version += 1;
    tl.playing = line.was_playing;
}

/// What is pasted, on one line.
pub fn one_line(text: &str) -> String {
    let mut s = String::new();
    for part in text.split(['\r', '\n']).filter(|p| !p.is_empty()) {
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(part);
    }
    s.chars().filter(|c| !c.is_control() || *c == '\t').map(|c| if c == '\t' { ' ' } else { c }).collect()
}

/// Ask the system for the text on its clipboard, on a thread of its own, so
/// that the view does not wait for it.
fn ask_clipboard() -> Arc<Mutex<Option<String>>> {
    let slot = Arc::new(Mutex::new(None));
    let tx = slot.clone();
    std::thread::spawn(move || {
        let tries: &[(&str, &[&str])] = if cfg!(windows) {
            &[("powershell", &["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard -Raw"])]
        } else if cfg!(target_os = "macos") {
            &[("pbpaste", &[])]
        } else {
            &[("wl-paste", &["-n"]), ("xclip", &["-o", "-selection", "clipboard"])]
        };
        for (cmd, args) in tries {
            let mut c = std::process::Command::new(cmd);
            c.args(*args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // no console window flashing up over the game
                c.creation_flags(0x0800_0000);
            }
            if let Ok(out) = c.output() {
                if out.status.success() {
                    if let Ok(mut s) = tx.lock() {
                        *s = Some(String::from_utf8_lossy(&out.stdout).into_owned());
                    }
                    return;
                }
            }
        }
        // (nothing to paste: the slot stays empty, and the line as it was)
    });
    slot
}

/// A script's `type:TEXT` step: each letter as the keyboard would give it,
/// pressed and let go, through the same messages a player's typing makes.
pub fn type_text(world: &mut World, text: &str) {
    for c in text.chars() {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            world.write_message(KeyboardInput {
                key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
                logical_key: Key::Character(c.to_string().into()),
                state,
                text: (state == ButtonState::Pressed).then(|| c.to_string().into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_keys_are_the_text_box_s_edits() {
        // the arrows, Up and Down between lines, with Ctrl a word and Shift to select (Lexi 94)
        assert_eq!(edit_for(&Key::ArrowLeft, false, false), Some(TextEdit::Left(false)));
        assert_eq!(edit_for(&Key::ArrowLeft, true, true), Some(TextEdit::WordLeft(true)));
        assert_eq!(edit_for(&Key::ArrowUp, false, true), Some(TextEdit::Up(true)));
        assert_eq!(edit_for(&Key::ArrowDown, false, false), Some(TextEdit::Down(false)));
        assert_eq!(edit_for(&Key::Home, false, false), Some(TextEdit::LineStart(false)));
        assert_eq!(edit_for(&Key::End, true, false), Some(TextEdit::TextEnd(false)));
        assert_eq!(edit_for(&Key::Backspace, true, false), Some(TextEdit::BackspaceWord));
        assert_eq!(edit_for(&Key::Delete, false, false), Some(TextEdit::Delete));
        assert_eq!(edit_for(&Key::Character("a".into()), true, false), Some(TextEdit::SelectAll));
        // a letter is typed, not an edit; Alt does nothing of its own (Lexi 79)
        assert_eq!(edit_for(&Key::Character("a".into()), false, false), None);
        assert_eq!(edit_for(&Key::Alt, false, false), None);
    }

    #[test]
    fn ctrl_z_takes_back_a_word_typed_or_erased_at_a_time() {
        let typed = TextEdit::Insert("a".into());
        assert_eq!(edit_kind(&typed), Some(EditKind::Typed));
        assert_eq!(edit_kind(&TextEdit::Insert(" ".into())), Some(EditKind::Other));
        assert_eq!(edit_kind(&TextEdit::Insert("pasted words".into())), Some(EditKind::Other));
        assert_eq!(edit_kind(&TextEdit::Backspace), Some(EditKind::Erased));
        assert_eq!(edit_kind(&TextEdit::Left(false)), None);
        // the first edit begins a step; letters typed one after another go on with it
        assert!(new_step(None, EditKind::Typed, 0.0));
        assert!(!new_step(Some((EditKind::Typed, 0.0)), EditKind::Typed, 0.5));
        // until a pause, a letter taken back, or a space or a paste, which is a step of its own
        assert!(new_step(Some((EditKind::Typed, 0.0)), EditKind::Typed, UNDO_PAUSE + 0.1));
        assert!(new_step(Some((EditKind::Typed, 0.0)), EditKind::Erased, 0.1));
        assert!(new_step(Some((EditKind::Other, 0.0)), EditKind::Other, 0.1));
    }

    use super::*;

    fn a_place() -> Place {
        Place {
            game: "a sandbox".into(),
            date: "March 1791".into(),
            map_year: 1790,
            at: (31.5, 29.25),
            yaw: 25.0,
            pitch: 52.0,
            dist: 14.0,
            chosen: Some("the town of Glenwick".into()),
            panel: Some("Markets, the region".into()),
            map: Some("price:coal".into()),
            making: Some("Glenwick".into()),
            showcase: false,
            season: 0.215,
            season_by: "the clock's date's".into(),
            speed: "running at Brisk".into(),
            pointer: Some("the works Bramham Mill, about 51 km east and 93 km south of the north-west corner".into()),
            following: None,
            window: "1920 by 1080, full screen, miniature focus on, at most 60 frames a second".into(),
            tilt: true,
            frames: Some("the last 10 seconds: 590 frames, 59.0 a second, median 9.3 ms, longest 31.0 ms".into()),
            log: Some("2026-11-26 053902.txt".into()),
        }
    }

    fn a_note(words: &str) -> Note {
        let about = About {
            island: "Planet 7, under the game's rules, on the new land".into(),
            settings: "from landfall, no settlers, rain=600,lakes=0, played to 1950".into(),
            anew: Some(("--new --sandbox --seed 7 --landfall --settlers off --island rain=600,lakes=0 --to 1950".into(), 1750)),
            kept_in: "kept in sandbox/island-7.json".into(),
            folder: Ok(PathBuf::from("notes")),
        };
        Note { words: words.into(), place: a_place(), about, name: "2026-11-26-03".into(), number: 3, when: "2026-11-26 05:41 UTC".into(), picture: true, asked: true }
    }

    #[test]
    fn a_notes_file_holds_her_words_as_typed_and_every_field() {
        // accents, capitals, punctuation and a colon of her own are hers, untouched
        let words = "Dunheath's towers look like toys: café-height, NOT 12 storeys!  (two spaces)";
        let text = a_note(words).text();
        assert_eq!(text.lines().next(), Some(format!("words: {words}").as_str()));
        for field in [
            "kept: 2026-11-26 05:41 UTC, the third note of the day",
            "island: Planet 7",
            "game: a sandbox, kept in sandbox/island-7.json",
            "clock: March 1791 (the map is of 1790), running at Brisk",
            "season: 0.215, spring: the clock's date's",
            "camera: looking at 31.500, 29.250",
            "chosen: the town of Glenwick",
            "under the pointer: the works Bramham Mill",
            "following: none",
            "panel: Markets, the region",
            "map view: price:coal",
            "making panel: Glenwick",
            "window: 1920 by 1080, full screen, miniature focus on, at most 60 frames a second",
            "frames: the last 10 seconds: 590 frames",
            "log: 2026-11-26 053902.txt, in the logs folder beside the saved games",
            "build: ",
            "picture: 2026-11-26-03.png",
            "stand here again: --season 0.215 --at 31.500,29.250 --yaw 25.00 --pitch 52.00 --dist 14.000 --overlay price:coal",
            "as a picture: --view 2026-11-26-03-again.png,1790,31.500,29.250,25.00,52.00,14.000,0.215,price:coal",
            "settings: from landfall, no settlers, rain=600,lakes=0, played to 1950",
            "the same planet anew, without what was chosen or done by hand in this game (only its saved game holds that): --new --sandbox --seed 7 --landfall --settlers off --island rain=600,lakes=0 --to 1950 --advance 41 --year 1790 --season 0.215 --at 31.500,29.250 --yaw 25.00 --pitch 52.00 --dist 14.000 --overlay price:coal",
        ] {
            assert!(text.lines().any(|l| l.starts_with(field)), "no line starting {field:?} in\n{text}");
        }
        // and nothing chosen reads as none, the plain map as plain
        let mut bare = a_note("x");
        (bare.place.chosen, bare.place.panel, bare.place.map, bare.place.making, bare.picture) = (None, None, None, None, false);
        (bare.place.pointer, bare.place.frames, bare.place.log, bare.place.tilt) = (None, None, None, false);
        bare.place.following = Some("a train".into());
        let text = bare.text();
        for field in [
            "chosen: none",
            "under the pointer: none",
            "following: a train",
            "panel: none",
            "map view: plain",
            "making panel: none",
            "frames: not counted (this run keeps no log)",
            "log: none kept in this run",
            "picture: none",
            // the miniature focus left off where it was off
            "stand here again: --season 0.215 --at 31.500,29.250 --yaw 25.00 --pitch 52.00 --dist 14.000 --no-tilt\n",
            "as a picture: --view 2026-11-26-03-again.png,1790,31.500,29.250,25.00,52.00,14.000,0.215 --no-tilt\n",
        ] {
            assert!(text.contains(field), "no {field:?} in\n{text}");
        }
        // the command line takes the line to stand there again as it stands, the season held
        let line = text.lines().find_map(|l| l.strip_prefix("stand here again: ")).unwrap();
        let args = crate::parse(&line.split_whitespace().map(String::from).collect::<Vec<_>>()).unwrap();
        assert!(args.season == Some(0.215) && !args.tilt && !args.showcase);
    }

    /// A note typed at the showcase says the showcase, and standing there again opens it, in the
    /// season it showed (Lexi's notes of 5 December 2026 said a recorded run of island 1).
    #[test]
    fn a_note_at_the_showcase_says_so_and_opens_it_again() {
        let mut note = a_note("The lone rock");
        note.about = About { island: "the showcase island, from the built-in map".into(), settings: "everything the game draws, set out on a hand-drawn map, with no game".into(), anew: None, kept_in: "nothing kept (the showcase is drawn afresh each time it opens)".into(), folder: Ok(PathBuf::from("notes")) };
        (note.place.game, note.place.showcase, note.place.season, note.place.chosen, note.place.panel, note.place.map, note.place.making) = ("the showcase island".into(), true, 0.55, Some("A rock: an island of one node (at the showcase)".into()), None, None, None);
        let text = note.text();
        for field in [
            "island: the showcase island, from the built-in map\n",
            "game: the showcase island, nothing kept",
            "chosen: A rock: an island of one node (at the showcase)\n",
            "stand here again: --showcase --season 0.550 --at 31.500,29.250 --yaw 25.00 --pitch 52.00 --dist 14.000\n",
            "as a picture: --showcase --view 2026-11-26-03-again.png,1790,31.500,29.250,25.00,52.00,14.000,0.550\n",
        ] {
            assert!(text.contains(field), "no {field:?} in\n{text}");
        }
        assert!(!text.contains("recorded") && !text.contains("the same planet anew"), "{text}");
        // and the camera reads back past the showcase's words
        let (_, at, yaw, _, dist) = read_back(&text).unwrap();
        assert!((at.0 - 31.5).abs() < 1e-3 && (yaw - 25.0).abs() < 1e-2 && (dist - 14.0).abs() < 1e-3);
        // which the command line takes as they stand
        let line = text.lines().find_map(|l| l.strip_prefix("stand here again: ")).unwrap();
        let args = crate::parse(&line.split_whitespace().map(String::from).collect::<Vec<_>>()).unwrap();
        assert!(args.showcase && args.season == Some(0.55));
    }

    #[test]
    fn the_camera_kept_reads_back_to_the_same_place() {
        let note = a_note("a word");
        let (words, at, yaw, pitch, dist) = read_back(&note.text()).unwrap();
        assert_eq!(words, "a word");
        let p = &note.place;
        assert!((at.0 - p.at.0).abs() < 1e-3 && (at.1 - p.at.1).abs() < 1e-3);
        assert!((yaw - p.yaw).abs() < 1e-2 && (pitch - p.pitch).abs() < 1e-2 && (dist - p.dist).abs() < 1e-3);
    }

    #[test]
    fn the_notes_of_this_build_are_listed_newest_first_and_a_picture_only_when_asked() {
        let dir = crate::saves::test_dir("notes-of-the-build");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, words) in [("2026-11-30-01", "first"), ("2026-11-30-02", "second")] {
            let mut note = a_note(words);
            (note.name, note.picture, note.asked) = (name.into(), false, false);
            write(&dir, &note).unwrap();
        }
        // a note of another build is not listed
        std::fs::write(dir.join("2026-11-29-01.txt"), "words: older\nbuild: 0123456789ab\n").unwrap();
        assert_eq!(of_the_build(&dir, COMMIT), vec![("2026-11-30-02".to_string(), "second".to_string()), ("2026-11-30-01".to_string(), "first".to_string())]);
        let (lines, folder) = list_lines(&Ok(dir.clone()));
        assert_eq!(lines[0], "2026-11-30-02  second");
        // the folder is given apart, as the link that opens it (Lexi 91)
        assert_eq!(folder.as_deref(), Some(dir.as_path()));
        // the text says no picture was asked for
        let text = std::fs::read_to_string(dir.join("2026-11-30-01.txt")).unwrap();
        assert!(text.contains("picture: none (not asked for)"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn notes_are_named_by_the_day_and_numbered_in_it() {
        let dir = crate::saves::test_dir("notes-named");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(next_name(&dir, "2026-11-26"), ("2026-11-26-01".to_string(), 1));
        let mut note = a_note("first");
        (note.name, note.number) = next_name(&dir, "2026-11-26");
        write(&dir, &note).unwrap();
        assert_eq!(next_name(&dir, "2026-11-26"), ("2026-11-26-02".to_string(), 2));
        // another day's notes and other files do not count
        std::fs::write(dir.join("2026-11-25-07.txt"), "words: older\n").unwrap();
        std::fs::write(dir.join("2026-11-26-01.png"), b"").unwrap();
        std::fs::write(dir.join("2026-11-26-x.txt"), "").unwrap();
        assert_eq!(next_name(&dir, "2026-11-26").1, 2);
        assert_eq!(of_the_day(&dir, "2026-11-26").len(), 1);
        assert_eq!(std::fs::read_to_string(dir.join("2026-11-26-01.txt")).unwrap().lines().next(), Some("words: first"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_day_and_time_are_greenwich_time() {
        assert_eq!(day_and_time(0), ("1970-01-01".to_string(), "00:00".to_string()));
        // 26 November 2026, 05:41:30 UTC
        assert_eq!(day_and_time(1_795_671_690), ("2026-11-26".to_string(), "05:41".to_string()));
        assert_eq!(day_and_time(951_782_400), ("2000-02-29".to_string(), "00:00".to_string()));
    }

    #[test]
    fn a_paste_is_one_line_and_ordinals_read_as_words() {
        assert_eq!(one_line("one\r\ntwo\nthree\tfour"), "one two three four");
        assert_eq!(one_line("\n"), "");
        assert_eq!((ordinal(1), ordinal(3), ordinal(10), ordinal(11), ordinal(22), ordinal(113)), ("first".into(), "third".into(), "tenth".into(), "11th".into(), "22nd".into(), "113th".into()));
    }
}
