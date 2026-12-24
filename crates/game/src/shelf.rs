//! What is kept on disc: physics, planets, games and settings, each by its name.
//!
//! ```text
//! planets/Oda.planet, Oda.png      a planet in one file, and its picture
//! games/Blackford/                 a game in a folder of its own (see `cellar`)
//! ```
//!
//! What the shelf shows of a thing stands in a short head of its file, so that a hundred
//! planets are listed without reading one of them.

use crate::cellar::Front;
use crate::paper::{self, Kind, cannot};
use crate::*;
use base::keep::{Unreadable, fingerprint, from_bytes, to_bytes};
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

pub use crate::inside::Inside;

/// The file in a game's folder that says what the game is.
pub(crate) const SHEET: &str = "game";
/// Its picture. Whoever draws puts it there; the shelf only looks whether it is.
pub(crate) const PICTURE: &str = "picture.png";

/// The folder where everything the player keeps lies.
pub struct Shelf { pub folder: PathBuf }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeptPlanet { pub path: PathBuf, pub name: String, pub seed: u64, pub games: usize, pub picture: Option<PathBuf> }

/// `path` is the folder of the game: hand it to [`Player::load`], [`Shelf::copy`] and
/// [`Shelf::delete`]. `kept` is in seconds since 1970.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeptGame {
    pub path: PathBuf, pub name: String, pub planet: String, pub day: Day, pub people: u32, pub picture: Option<PathBuf>, pub kept: u64,
    pub fits: Fits,
    /// What tells it from another of the same region: how it began, and what the player did.
    pub start: board::Start,
    pub edits: usize,
    pub histories: usize,
    pub notes: usize,
}

/// Can this version of the game go on with what another has kept?
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fits {
    /// It opens in the month it was left.
    Whole,
    /// Its years were written in an older form. What the player made of it can be read, so its
    /// history can be lived again from the first year, in a game of its own ([`Shelf::again`]).
    Again,
    /// What was known of goods and recipes then is written in an older form. The same region can
    /// be begun again with what is known now, and without the player's edits: they name goods
    /// and recipes by a number that may be another one's today.
    Anew,
    /// Nothing of it can be read but which version wrote it, if that. It is left as it is.
    No { version: Option<String> },
}

/// The head of a planet's file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct PlanetFront { pub name: String, pub seed: u64 }

impl PlanetFront {
    pub fn of(planet: &Planet) -> PlanetFront { PlanetFront { name: planet.name.clone(), seed: planet.settings.seed } }
}

impl Shelf {
    /// The usual place for this computer, or beside the program if a folder `saves` is there.
    pub fn usual() -> Shelf {
        let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|f| f.join("saves"))).filter(|f| f.is_dir());
        let folder = beside.or_else(of_this_computer).unwrap_or_else(|| PathBuf::from("saves"));
        Shelf { folder }
    }

    /// Every kept planet, by name.
    pub fn planets(&self) -> Vec<KeptPlanet> {
        let marks: Vec<u64> = self.game_folders().iter().filter_map(|f| paper::head::<Front>(&f.join(SHEET), Kind::Game).ok()).map(|(front, _)| front.planet_mark).collect();
        let mut out: Vec<KeptPlanet> = self
            .planet_files()
            .into_iter()
            .filter_map(|path| {
                let (front, mark) = paper::head::<PlanetFront>(&path, Kind::Planet).ok()?;
                let games = marks.iter().filter(|m| **m == mark).count();
                let picture = Some(self.picture_of(&path)).filter(|p| p.is_file());
                Some(KeptPlanet { path, name: front.name, seed: front.seed, games, picture })
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.path.cmp(&b.path)));
        out
    }

    /// Every kept game, the one kept last first. So the first is the one to continue.
    pub fn games(&self) -> Vec<KeptGame> {
        let mut out: Vec<KeptGame> = self
            .game_folders()
            .into_iter()
            .filter_map(|path| {
                let picture = Some(self.picture_of(&path)).filter(|p| p.is_file());
                let sheet = paper::read::<Front>(&path.join(SHEET), Kind::Game).and_then(|(front, body)| Ok((front, from_bytes::<crate::cellar::Sheet>(&body)?)));
                let Ok((front, sheet)) = sheet else {
                    // Named by its folder, and as old as its file: that much can always be told.
                    let version = paper::written_by(&path.join(SHEET)).filter(|v| v != paper::version());
                    let name = path.file_name()?.to_string_lossy().to_string();
                    let kept = fs::metadata(path.join(SHEET)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                    return Some(KeptGame { path, name, planet: String::new(), day: Day::FIRST, people: 0, picture, kept, fits: Fits::No { version }, start: Default::default(), edits: 0, histories: 0, notes: 0 });
                };
                let fits = match crate::pieces::Heap::form(&path.join("years")) {
                    _ if !reads_facts(&path) => Fits::Anew,
                    Some(form) if form != world::FORM.to_le_bytes() => Fits::Again,
                    _ => Fits::Whole,
                };
                let edits = sheet.histories.iter().find(|h| h.id == sheet.played).map_or(0, |h| h.edits.len());
                Some(KeptGame { path, name: front.name, planet: front.planet, day: front.day, people: front.people, picture, kept: front.kept, fits, start: sheet.beginning.start, edits, histories: sheet.histories.len(), notes: sheet.notes.len() })
            })
            .collect();
        out.sort_by(|a, b| b.kept.cmp(&a.kept).then_with(|| a.path.cmp(&b.path)));
        out
    }

    /// Keeps a planet under its name. The same planet is kept once; another of the same
    /// name gets a number behind it.
    pub fn keep_planet(&self, planet: &Planet) -> Result<PathBuf, Unreadable> {
        let bytes = to_bytes(planet);
        if let Some(there) = self.planet_known_by(fingerprint(&bytes)) { return Ok(there); }
        let folder = self.folder.join("planets");
        let path = first_free(&folder, &file_name(&planet.name, "Planet"), ".planet");
        paper::write(&path, Kind::Planet, &PlanetFront::of(planet), &bytes).map_err(|e| cannot(&path, e))?;
        Ok(path)
    }

    pub fn planet(&self, path: &Path) -> Result<Planet, Unreadable> {
        let (_, body) = paper::read::<PlanetFront>(path, Kind::Planet)?;
        from_bytes(&body).map_err(|e| cannot(path, e.0))
    }

    /// Throws away a planet with its picture, or a game with its folder. Nothing outside the
    /// shelf is touched.
    pub fn delete(&self, path: &Path) -> io::Result<()> {
        if !path.starts_with(&self.folder) || path == self.folder { return Err(io::Error::new(io::ErrorKind::PermissionDenied, "not on this shelf")); }
        if path.is_dir() {
            if !path.join(SHEET).is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a kept game")); }
            return fs::remove_dir_all(path);
        }
        let picture = self.picture_of(path);
        fs::remove_file(path)?;
        if picture.is_file() { fs::remove_file(picture)?; }
        Ok(())
    }

    /// A second game that goes on from where the first was kept. Takes little room: what
    /// never changes is shared on the disc.
    pub fn copy(&self, path: &Path) -> Result<PathBuf, Unreadable> {
        let (mut front, _) = paper::head::<Front>(&path.join(SHEET), Kind::Game)?;
        let (_, sheet) = paper::read::<Front>(&path.join(SHEET), Kind::Game)?;
        let to = self.room_for(&front.name);
        if let Some(name) = to.file_name().and_then(|n| n.to_str()) { front.name = name.to_string(); }
        front.kept = seconds_now();
        let copied = (|| {
            share_all(path, &to)?;
            paper::write(&to.join(SHEET), Kind::Game, &front, &sheet)
        })();
        copied.map(|_| to.clone()).map_err(|e| cannot(&to, e))
    }

    /// A new game that begins as another did, with the same edits on the same days, and has
    /// none of its years: they are lived again when it is opened. The old one is not touched.
    /// Where its facts cannot be read it gets the ones given here, has no edits, and stands at
    /// its first day ([`Fits::Anew`]).
    pub fn again(&self, path: &Path, facts: &Catalogue) -> Result<PathBuf, Unreadable> {
        let (mut front, mut body) = paper::read::<Front>(&path.join(SHEET), Kind::Game)?;
        let anew = !reads_facts(path);
        if anew {
            let mut sheet: crate::cellar::Sheet = from_bytes(&body)?;
            sheet.histories.retain(|h| h.from.is_none());
            for h in &mut sheet.histories { h.edits.clear(); }
            sheet.played = sheet.histories.first().map(|h| h.id).ok_or_else(|| Unreadable("it has no first history".to_string()))?;
            sheet.left.clear();
            sheet.compared_since = None;
            (front.day, front.people) = (sheet.beginning.first_day(), 0);
            body = to_bytes(&sheet);
        }
        let to = self.room_for(&front.name);
        if let Some(name) = to.file_name().and_then(|n| n.to_str()) { front.name = name.to_string(); }
        front.kept = seconds_now();
        let made = (|| {
            fs::create_dir_all(&to)?;
            pieces::share(&path.join("planet"), &to.join("planet"))?;
            if anew { paper::write(&to.join("facts"), Kind::Facts, &(), &to_bytes(facts))?; } else { pieces::share(&path.join("facts"), &to.join("facts"))?; }
            if path.join(PICTURE).is_file() { fs::copy(path.join(PICTURE), to.join(PICTURE))?; }
            paper::write(&to.join(SHEET), Kind::Game, &front, &body)
        })();
        made.map(|_| to.clone()).map_err(|e| cannot(&to, e))
    }

    /// Another name for a kept game. Its folder keeps the old one, which nobody sees.
    pub fn rename(&self, path: &Path, name: &str) -> Result<(), Unreadable> {
        let sheet = path.join(SHEET);
        let (mut front, body) = paper::read::<Front>(&sheet, Kind::Game)?;
        front.name = name.to_string();
        paper::write(&sheet, Kind::Game, &front, &body).map(|_| ()).map_err(|e| cannot(&sheet, e))
    }

    /// Where the picture of a kept planet or game belongs, for whoever draws it.
    pub fn picture_of(&self, path: &Path) -> PathBuf {
        if path.extension().is_some_and(|e| e == "planet") { path.with_extension("png") } else { path.join(PICTURE) }
    }

    /// A folder for a new game of this name, that no other game has.
    pub fn room_for(&self, name: &str) -> PathBuf { first_free(&self.folder.join("games"), &file_name(name, "Game"), "") }

    /// The shelf on which a game's folder stands, if it stands on one.
    pub(crate) fn around(game: &Path) -> Option<Shelf> {
        let games = game.parent()?;
        (games.file_name()? == "games").then_some(())?;
        Some(Shelf { folder: games.parent()?.to_path_buf() })
    }

    pub(crate) fn planet_known_by(&self, mark: u64) -> Option<PathBuf> {
        self.planet_files().into_iter().find(|p| paper::head::<PlanetFront>(p, Kind::Planet).is_ok_and(|(_, m)| m == mark))
    }

    /// Those on the shelf, and after them those that were packed with the program: they are the
    /// game's own, and are never deleted from here.
    fn planet_files(&self) -> Vec<PathBuf> {
        let is_one = |p: &Path| p.extension().is_some_and(|e| e == "planet");
        let mut all = listed(&self.folder.join("planets"), is_one);
        for folder in packed() { all.extend(listed(&folder, is_one)); }
        all
    }
    /// Does it lie on this shelf, where the player may throw it away?
    pub fn is_own(&self, path: &Path) -> bool { path.starts_with(&self.folder) }
    fn game_folders(&self) -> Vec<PathBuf> { listed(&self.folder.join("games"), |p| p.join(SHEET).is_file()) }
}

/// Can the facts that a game was begun with still be read? They are tried, because a number that
/// somebody has to raise whenever a good or a recipe learns something new would be forgotten.
fn reads_facts(game: &Path) -> bool {
    paper::read::<()>(&game.join("facts"), Kind::Facts).is_ok_and(|(_, body)| from_bytes::<Catalogue>(&body).is_ok_and(|all| to_bytes(&all).len() == body.len()))
}

/// Where a packed copy of the game has its ready planets: beside the program, or on a Mac among
/// the resources of the app.
fn packed() -> Vec<PathBuf> {
    let program = std::env::current_exe().ok();
    let beside = program.as_ref().and_then(|p| p.parent());
    beside.into_iter().flat_map(|f| [f.join("planets"), f.join("../Resources/planets")]).filter(|f| f.is_dir()).collect()
}

fn listed(folder: &Path, wanted: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| wanted(p)).collect();
    out.sort();
    out
}

/// Everything in a folder except its sheet and unfinished files.
fn share_all(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let path = entry?.path();
        let Some(name) = path.file_name() else { continue };
        if name == SHEET || path.extension().is_some_and(|e| e == "part") { continue; }
        // A picture is drawn anew in its place, so it must not be the same file.
        if path.is_dir() { share_all(&path, &to.join(name))?; } else if name == PICTURE { fs::copy(&path, to.join(name))?; } else { pieces::share(&path, &to.join(name))?; }
    }
    Ok(())
}

/// The folder in which programs keep what belongs to one person on this one computer. The
/// years of a game are large, so on Windows it is the one that does not travel between
/// computers.
fn of_this_computer() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(target_os = "windows") {
        from("LOCALAPPDATA").map(|f| f.join("Isolated State"))
    } else if cfg!(target_os = "macos") {
        from("HOME").map(|f| f.join("Library/Application Support/Isolated State"))
    } else {
        from("XDG_DATA_HOME").or_else(|| from("HOME").map(|f| f.join(".local/share"))).map(|f| f.join("isolated-state"))
    }
}

/// A name as a file can bear it on every system.
fn file_name(name: &str, otherwise: &str) -> String {
    let plain: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(80).collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = plain.trim_end_matches('.').trim_start_matches('.').trim();
    // Windows still keeps these names for its own devices.
    let device = plain.split('.').next().unwrap_or("").to_ascii_uppercase();
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str()) || (device.len() == 4 && (device.starts_with("COM") || device.starts_with("LPT")));
    if plain.is_empty() { otherwise.to_string() } else if taken { format!("{plain} {otherwise}") } else { plain.to_string() }
}

fn first_free(folder: &Path, name: &str, ending: &str) -> PathBuf {
    (1..)
        .map(|n| folder.join(if n == 1 { format!("{name}{ending}") } else { format!("{name} {n}{ending}") }))
        .find(|p| !p.exists())
        .unwrap_or_else(|| folder.join(name))
}

/// Seconds since 1970, for the shelf alone. Nothing in a region ever hears of it.
#[allow(clippy::disallowed_methods)]
pub(crate) fn seconds_now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
