//! A kept planet: what makes the region of a planet the core plays, from its
//! number and its settings, and the file it is kept in (`cache_path`).
//!
//! Everything between the globe crate and a kept planet's bytes is in this
//! file: the planet made and worn (`isostate_globe::make`, `wear`), the region
//! chosen (`chosen`) and laid flat (`Area::from_flat`), the small map of the
//! whole planet (`whole_map`, `Views`), and the file written (`to_bytes`).
//! The file's name carries a key of this file, the globe crate, the crates it
//! uses and the compiler (`maker.rs`, taken when the game is built), so that a
//! kept planet is read only by a game whose code would make it the same, and
//! a new version of the game keeps every planet whose making did not change.
//!
//! So this file reaches nothing of the core but `GlobeParams`, by its
//! `settings`, which are in the key, and its `at`, which is in the name: the
//! test `tests/planet_key.rs` fails if it comes to call anything else of the
//! core, so that nothing outside the hashed files can change a planet
//! without changing its name.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use isostate_globe::flat::{self, Flat, Frame};
use isostate_globe::{Settings, Worn, m};
pub use isostate_matter::crust::NodeDeposit;

use super::GlobeParams;

/// The version of how a kept planet's file is laid out: raised by hand
/// whenever the order or the kinds of what `to_bytes` writes change, so that
/// a file of another layout is never read as this one. It is in the planet's
/// name (`planet_name`) and at the head of the file. (What the planet is made
/// of needs no raising by hand: the maker's key in the name moves by itself
/// with the code, `maker.rs`.)
///
/// 2 (14 December 2026): the planet's sines, exponentials and powers are
/// the pure-Rust `libm`'s (`isostate_globe::m`) and no longer the system's,
/// so that a planet is the same to the byte on Windows, Linux and the Mac;
/// every planet's bytes moved, its settings did not.
///
/// 3 (15 December 2026): an `Area` carries each node's depth to the top of
/// its coal and iron and what of them shows at the surface (`coal_top_m`,
/// `coal_shown`; prospecting's stage 1, docs/designs/prospecting.md). The
/// planet and its ground are as they were, to the bit: only what is handed
/// over grew, so `FORMAT_SINCE` stays where it was.
///
/// 4 (18 December 2026): an `Area` carries, in place of coal and iron, every
/// deposit matter's crust lays under each node (`deposits`, goods.md, piece 4),
/// read from the planet as the region is handed over. The planet and its
/// ground are as they were: every kept region is made once more from its
/// planet, which the new number in its name asks for.
pub const FORMAT: u32 = 4;

// ------------------------------------------------------------------ what is kept

/// A lake of the area.
#[derive(Clone, Debug, PartialEq)]
pub struct AreaLake {
    pub level_m: f64,
    pub area_km2: f64,
    pub depth_m: f64,
    /// Its middle, cell units.
    pub x: f32,
    pub y: f32,
    /// The node it spills through, or `NONE` (a closed lake, or one that
    /// runs out across the frontier).
    pub outlet: u32,
    /// What flows out, m³/s.
    pub outflow: f64,
    /// A closed lake with water in it.
    pub salt: bool,
}

/// Each cell's climate, month by month (January first), at the cell's mean
/// ground: what a plant or a farmer asks of a place. `Landform::climate`.
///
/// For the catalogue of living things (the viewer's `living.rs`, on another
/// branch, which works out its own `Climate::of` from the same twelve
/// months): a cell's `season(c, tilt_deg)`, the four numbers a plant asks
/// of a place, worked out as the land reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Months {
    pub w: usize,
    pub h: usize,
    /// Mean temperature, °C.
    pub temp_c: Vec<[f32; 12]>,
    /// Rain, mm.
    pub rain_mm: Vec<[f32; 12]>,
    /// Runoff, mm: rain less Thornthwaite's evaporation, where more.
    pub runoff_mm: Vec<[f32; 12]>,
    /// The Köppen class (`isostate_globe::Koppen as u8`).
    pub koppen: Vec<u8>,
    /// The cell's middle's latitude, degrees north.
    pub lat_deg: Vec<f32>,
}

/// What the core keeps of the played area of a planet, and builds the land
/// from: the `Flat` less what only the globe's checks read.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    /// Cells across and down, and nodes to a cell's side.
    pub w: usize,
    pub h: usize,
    pub fine: usize,
    // nodes, row-major
    pub sea: Vec<bool>,
    /// The ground, m against the sea (the sea's floor, a lake's bed, the ice's top).
    pub ground_m: Vec<f32>,
    /// The loose cover, m, and today's ice, m.
    pub laid_m: Vec<f32>,
    pub ice_m: Vec<f32>,
    /// The core's seven rocks (`landform::ROCK_*`), 255 under the sea.
    pub rock: Vec<u8>,
    /// The deposit types matter's crust lays (`isostate_matter::crust::deposit_types`),
    /// by name and with the ground the game digs each as, in the order `deposits`
    /// numbers them when the region was made.
    pub kinds: Vec<(String, String)>,
    /// Node k's deposits are `deposits[dep_first[k]..dep_first[k + 1]]`: each a
    /// type of `kinds` with its intensity within a working's reach (0 to 1, as
    /// the planet's columns grade coal and iron over 255), its depth below the
    /// ground to its top and the part of it that shows
    /// (`isostate_matter::crust::region`; prospecting's `prospect::Deposits`).
    pub dep_first: Vec<u32>,
    pub deposits: Vec<NodeDeposit>,
    /// Where each node's water goes, or `NONE` (`end` says why: a closed lake
    /// or basin, the frontier).
    pub rcv: Vec<u32>,
    pub end: Vec<u8>,
    /// Land nodes, each after the node its water goes to.
    pub order: Vec<u32>,
    /// The water's surface, m.
    pub surface_m: Vec<f64>,
    /// Mean discharge, m³/s, and the area draining through, km².
    pub q: Vec<f32>,
    pub area_km2: Vec<f32>,
    /// The lake a node lies under, or `NONE`.
    pub lake: Vec<u32>,
    pub lakes: Vec<AreaLake>,
    /// Water running in across the frontier: the node it comes in at and m³/s.
    pub inflow: Vec<(u32, f32)>,
    // cells
    pub months: Months,
    /// The area's middle, degrees, and the planet's radius, km.
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub radius_km: f64,
    /// The year's wind at the middle, as the map has it (x across, y down), a unit vector.
    pub wind: (f64, f64),
    /// A small map of the whole planet (longitude across, latitude down,
    /// `map_w` by `map_h`, RGB) and the played area's outline on it, as
    /// points in fractions of the map's width and height.
    pub map_w: usize,
    pub map_h: usize,
    pub map_rgb: Vec<u8>,
    pub outline: Vec<(f32, f32)>,
    /// What the water faults the hand-over found, if any (`Flat::faults`).
    pub faults: Vec<String>,
}

/// The planet's small map's size, pixels.
pub const MAP_W: usize = 240;
pub const MAP_H: usize = 120;

impl Area {
    /// What the core keeps of the area `f` of the worn planet `w`.
    pub fn from_flat(p: &isostate_globe::Planet, w: &Worn, f: &Flat) -> Area {
        use isostate_globe::grid::{from_lat_lon, V3};
        let (cw, ch) = (f.frame.w, f.frame.h);
        let cell_km = f.frame.cell_m / 1000.0;
        let lat_of = |q: V3| m::asin(q[2].clamp(-1.0, 1.0)).to_degrees();
        let mut lat_deg = Vec::with_capacity(cw * ch);
        for y in 0..ch {
            for x in 0..cw {
                lat_deg.push(lat_of(f.point((x as f64 + 0.5) * cell_km, (y as f64 + 0.5) * cell_km)) as f32);
            }
        }
        // the wind at the middle, through the year: east and north on the planet, x and -y here
        let mid = from_lat_lon(f.area.lat, f.area.lon);
        let cc = p.climate.grid.cell_of(mid);
        let (mut e, mut nn) = (0.0f64, 0.0f64);
        for m in 0..12 {
            e += p.climate.wind[m][cc][0] as f64;
            nn += p.climate.wind[m][cc][1] as f64;
        }
        let l = m::hypot(e, nn);
        let wind = if l > 1e-9 { (e / l, -nn / l) } else { (1.0, 0.0) };
        // the planet's small map, and the area's outline on it
        let map_rgb = whole_map(w);
        let (fw_km, fh_km) = (cw as f64 * cell_km, ch as f64 * cell_km);
        let mut outline = Vec::new();
        for k in 0..=64 {
            let t = k as f64 / 16.0;
            let (fx, fy) = match k / 16 {
                0 => (t * fw_km, 0.0),
                1 => (fw_km, (t - 1.0) * fh_km),
                2 => ((3.0 - t) * fw_km, fh_km),
                _ => (0.0, (4.0 - t).max(0.0) * fh_km),
            };
            let q = f.point(fx, fy);
            let (lat, lon) = (m::asin(q[2].clamp(-1.0, 1.0)), m::atan2(q[1], q[0]));
            outline.push((((lon.to_degrees() + 180.0) / 360.0) as f32, ((90.0 - lat.to_degrees()) / 180.0) as f32));
        }
        // the deposits, laid from the planet in hand (goods.md, piece 4)
        let crust = isostate_matter::crust::region(p, w, f);
        let kinds = isostate_matter::crust::deposit_types().iter().map(|t| (t.name.clone(), t.ground.clone())).collect();
        Area {
            w: cw,
            h: ch,
            fine: f.frame.fine,
            sea: f.sea.clone(),
            ground_m: f.ground_m.clone(),
            laid_m: f.laid_m.clone(),
            ice_m: f.ice_m.clone(),
            rock: f.core_rock.clone(),
            kinds,
            dep_first: crust.first,
            deposits: crust.list,
            rcv: f.rcv.clone(),
            end: f.end.clone(),
            order: f.order.clone(),
            surface_m: f.surface_m.clone(),
            q: f.q.clone(),
            area_km2: f.area_km2.clone(),
            lake: f.lake.clone(),
            lakes: f
                .lakes
                .iter()
                .map(|l| AreaLake { level_m: l.level_m, area_km2: l.area_km2, depth_m: l.depth_m, x: l.x, y: l.y, outlet: l.outlet, outflow: l.outflow, salt: l.salt })
                .collect(),
            inflow: f.frontier.inflow.iter().map(|c| (c.node, c.q)).collect(),
            months: Months {
                w: cw,
                h: ch,
                temp_c: f.temp_c.clone(),
                rain_mm: f.rain_mm.clone(),
                runoff_mm: f.runoff_mm.clone(),
                koppen: f.koppen.iter().map(|&k| k as u8).collect(),
                lat_deg,
            },
            lat_deg: f.area.lat.to_degrees(),
            lon_deg: f.area.lon.to_degrees(),
            radius_km: f.area.radius_km,
            wind,
            map_w: MAP_W,
            map_h: MAP_H,
            map_rgb,
            outline,
            faults: f.faults(),
        }
    }

    pub fn fw(&self) -> usize {
        self.w * self.fine
    }
    pub fn fh(&self) -> usize {
        self.h * self.fine
    }
    /// Node k's deposits.
    pub fn deposits_at(&self, k: usize) -> &[NodeDeposit] {
        &self.deposits[self.dep_first[k] as usize..self.dep_first[k + 1] as usize]
    }
}

// ------------------------------------------------------------------ the cache

static CACHE_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static CARRIED_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static MAKING: Mutex<()> = Mutex::new(());

/// Where made planets' areas are kept: the folder set by `set_cache_dir` (the
/// viewer sets one beside its saved games), else `ISOSTATE_GLOBE_CACHE` from
/// the environment, else `isostate-globe` in the machine's temporary folder.
/// Reading one in place of making it gives the same land to the bit.
pub fn cache_dir() -> PathBuf {
    if let Some(d) = CACHE_DIR.lock().ok().and_then(|d| d.clone()) {
        return d;
    }
    match std::env::var_os("ISOSTATE_GLOBE_CACHE") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => std::env::temp_dir().join("isostate-globe"),
    }
}

/// How many planets the folder `set_cache_dir` names keeps (the viewer's,
/// beside the saved games): the four last made or played. Each is 9 to 10 MB
/// and every new knob setting makes one, so eight are about 77 MB; four is
/// a game's planet and three tried beside it, and one pruned is made again
/// in a minute when it is asked for. A folder named by `ISOSTATE_GLOBE_CACHE`
/// or the temporary folder is never pruned, so that a sweep over eight
/// islands keeps all eight.
pub const PLANETS_KEPT: usize = 4;

/// Keep made planets' areas in `dir` from now on, the last `PLANETS_KEPT` made
/// or played and no more.
pub fn set_cache_dir(dir: PathBuf) {
    if let Ok(mut d) = CACHE_DIR.lock() {
        *d = Some(dir);
    }
}

/// Look in `dir` too for a planet's area before one is made: the folder of
/// planets a release carries beside the program (docs/RELEASING.md), so that
/// the first game does not wait a minute for its planet. A carried planet is
/// read where it lies and never written, pruned or marked played, and it is
/// used only when its file's name is the one `cache_path` gives: the same
/// format, version, number and settings. One made by another version is not
/// found, and the planet is made and kept as ever.
pub fn set_carried_dir(dir: PathBuf) {
    if let Ok(mut d) = CARRIED_DIR.lock() {
        *d = Some(dir);
    }
}

/// The carried planet for a kept planet's file, if a release carries it: the
/// file of the same name in the carried folder.
fn carried(planet: &Path, dir: Option<&Path>) -> Option<PathBuf> {
    let p = dir?.join(planet.file_name()?);
    p.is_file().then_some(p)
}

fn carried_for(planet: &Path) -> Option<PathBuf> {
    let dir = CARRIED_DIR.lock().ok().and_then(|d| d.clone());
    carried(planet, dir.as_deref())
}

fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}
const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

/// The key of the code that makes a planet: a hash of the globe crate, this
/// file, the crates the globe uses and the compiler's version, taken by the
/// core's build script (`maker.rs` says what and why), 16 hexadecimal digits.
/// The same commit gives the same key on Windows, Linux and the Mac.
pub const MAKER: &str = env!("ISOSTATE_PLANET_MAKER");

/// The file a planet's area is kept in: by the island's number, the globe's
/// settings (every one, as the knobs set them), `FORMAT` and the key of the
/// code that makes a planet (`MAKER`), and not by the game's version, so that
/// a planet is made again when its making changes and only then. A region the player
/// put somewhere (`GlobeParams::at`) is kept beside the planet's own, its
/// name the planet's with a key of the place after it
/// (`planet-7-873c31272021cc03-1f0c5a9d33e2b7a4.bin`); the region as the game
/// comes keeps the name it always had.
pub fn cache_path(seed: u64, g: &GlobeParams) -> Result<PathBuf, String> {
    let planet = planet_name(seed, g)?;
    Ok(cache_dir().join(match g.at() {
        None => format!("{planet}.bin"),
        Some((la, lo)) => format!("{planet}-{:016x}.bin", fnv(format!("{} {}", la.to_bits(), lo.to_bits()).as_bytes(), FNV0)),
    }))
}

/// The start of the name of every file that keeps a region of this planet:
/// `planet-7-873c31272021cc03`. The planet's own view keeps its globe under
/// it too (`planet-7-873c31272021cc03.globe`, `isostate-planet`).
pub fn planet_name(seed: u64, g: &GlobeParams) -> Result<String, String> {
    let s = g.settings()?;
    let key = format!("{FORMAT} {MAKER} {seed} {}", serde_json::to_string(&s).map_err(|e| e.to_string())?);
    Ok(format!("planet-{seed}-{:016x}", fnv(key.as_bytes(), FNV0)))
}

/// Whether the area for this island and these knobs is kept on disk already,
/// or carried by the release.
pub fn cached(seed: u64, g: &GlobeParams) -> bool {
    cache_path(seed, g).is_ok_and(|p| p.is_file() || carried_for(&p).is_some())
}

/// The area for island `seed` under the knobs `g`: read from disk where it is
/// kept, else read from the release's carried planets, else made (about a
/// minute on all threads) and kept.
pub fn area(seed: u64, g: &GlobeParams) -> Result<Area, String> {
    let path = cache_path(seed, g)?;
    let pruned = CACHE_DIR.lock().ok().is_some_and(|d| d.is_some());
    if let Some(a) = read(&path) {
        if pruned {
            played(&path);
        }
        return Ok(a);
    }
    // a carried planet that cannot be read (cut short, its checksum wrong) is passed over
    if let Some(a) = carried_for(&path).and_then(|p| read(&p)) {
        return Ok(a);
    }
    // one planet made at a time in a program: a second ask waits, and reads what the first kept
    let _making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = read(&path) {
        return Ok(a);
    }
    // and no planet by two programs at once, whatever the folder: the core's tests are eighty
    // programs side by side, and each would make the same planet on all threads. Different
    // planets are made side by side by different programs
    let _turn = Turn::take(&path);
    if let Some(a) = read(&path) {
        return Ok(a);
    }
    let a = make_in_turn(seed, &g.settings()?, g.at(), planet_name(seed, g).ok())?;
    // a folder that cannot be written to costs only the time: the area is made again next time
    let _ = write(&path, &a);
    if pruned && let Some(dir) = path.parent() {
        prune(dir, PLANETS_KEPT);
    }
    Ok(a)
}

/// A program's turn at making one planet in a folder of kept planets: a file
/// beside the planet's own, named as it is with `.making` for `.bin`
/// (`planet-7-873c31272021cc03.making`), held under the system's lock by the
/// one program that may make that planet, and removed when it has done.
/// Another program that wants the same planet waits for the lock (looking
/// every fifth of a second, and no longer once the planet is kept). The
/// system lets a lock go with the program that held it, however it ended, so
/// a file left by a program that quit or died while its planet was made is
/// taken at once. Where the folder cannot be written the turn is nobody's and
/// the planet is made anyway.
///
/// Until 18 December 2026 the lock was the file being there, taken by
/// whoever made it first, and a program that quit while a planet was made
/// left it behind: the next start waited ten minutes for it to go stale.
///
/// The lock is one a planet (since 5 December 2026; it was one a folder,
/// `making.lock`, for a day), so programs that want different planets make
/// them side by side: the core's tests on a machine with no planet kept make
/// theirs so (ten planets in 796 seconds on 5 December 2026, where eleven one
/// after another took 1,305). A planet's making already uses every thread, so
/// side by side they share the machine and the gain is small: about eighty
/// seconds a planet either way. Two programs still never make the same
/// planet, and one program still makes one planet at a time (`MAKING`).
struct Turn(Option<PathBuf>, Option<std::fs::File>);

/// The lock's file for a kept planet's file.
fn turn_file(planet: &Path) -> PathBuf {
    planet.with_extension("making")
}

/// How many times running a lock's file may not be opened before the folder
/// is taken for one that cannot be written to (a fifth of a second apart).
const TURN_REFUSED: usize = 25;

impl Turn {
    fn take(planet: &Path) -> Turn {
        let Some(dir) = planet.parent() else { return Turn(None, None) };
        if std::fs::create_dir_all(dir).is_err() {
            return Turn(None, None);
        }
        let lock = turn_file(planet);
        let mut refused = 0;
        loop {
            if planet.is_file() {
                return Turn(None, None);
            }
            match std::fs::File::options().read(true).write(true).create(true).truncate(false).open(&lock) {
                Ok(mut f) => match f.try_lock() {
                    Ok(()) => {
                        use std::io::Write;
                        let _ = f.set_len(0);
                        let _ = writeln!(f, "{}", std::process::id());
                        return Turn(Some(lock), Some(f));
                    }
                    Err(std::fs::TryLockError::WouldBlock) => {}
                    Err(std::fs::TryLockError::Error(_)) => return Turn(None, None),
                },
                // (a lock's file just given up may refuse to be opened for a moment while it goes)
                Err(_) if refused < TURN_REFUSED => refused += 1,
                Err(_) => return Turn(None, None),
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // (the lock let go, then its file taken away)
        drop(self.1.take());
        if let Some(p) = &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Mark a kept planet as played now, so that pruning keeps it.
fn played(path: &Path) {
    if let Ok(f) = std::fs::File::options().append(true).open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// Keep the `n` planets in `dir` last made or played (`planet-*.bin`, by the
/// time each was last written or played) and delete the rest. Returns how
/// many were deleted. Nothing else in the folder is touched.
pub fn prune(dir: &Path, n: usize) -> usize {
    let Ok(list) = std::fs::read_dir(dir) else { return 0 };
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = list
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with("planet-") && f.ends_with(".bin")))
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    kept.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    kept.iter().skip(n).filter(|(_, p)| std::fs::remove_file(p).is_ok()).count()
}

/// Keep `a` on disk as the area for island `seed` under the knobs `g` (a test
/// keeps a small planet so in place of the full one).
pub fn keep(seed: u64, g: &GlobeParams, a: &Area) -> Result<(), String> {
    let path = cache_path(seed, g)?;
    write(&path, a).map_err(|e| format!("{}: {e}", path.display()))
}

/// The small planet of the globe's own tests (the plates on 48 cells a side,
/// the wear on 48, 72 and 96: seconds where the full planet takes a minute),
/// for the core's and the viewer's tests to make and `keep` in the full one's place.
pub fn small_planet() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: isostate_globe::Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Default::default() }, ..Settings::default() }
}

/// Make the planet, wear it, find its played area and lay it flat.
pub fn make(seed: u64, s: &Settings) -> Result<Area, String> {
    make_at(seed, s, None)
}

/// `make`, the region laid where the player put it (`at`, degrees north and
/// east; `chosen`), or where the game puts it when `at` is None.
pub fn make_at(seed: u64, s: &Settings, at: Option<(f64, f64)>) -> Result<Area, String> {
    make_in_turn(seed, s, at, None)
}

fn make_in_turn(seed: u64, s: &Settings, at: Option<(f64, f64)>, planet: Option<String>) -> Result<Area, String> {
    let pw = match planet.as_deref().and_then(in_hand) {
        Some(pw) => pw,
        None => {
            // (the planet in hand, if another, is let go before this one is made: one is held at a time)
            if let Ok(mut h) = IN_HAND.lock() {
                *h = None;
            }
            isostate_globe::progress::say("the plates");
            MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let p = isostate_globe::make(seed, s);
            isostate_globe::progress::say("the rivers' wear");
            let w = isostate_globe::wear(&p);
            // the whole planet's views, kept beside its regions (a folder that cannot be written to
            // costs only the views)
            if let Some(name) = &planet {
                let _ = write_bytes(&cache_dir().join(format!("{name}.views")), &views_to_bytes(&Views::of(&p, &w)));
            }
            let pw = std::sync::Arc::new((p, w));
            if let Some(name) = planet {
                hold(name, pw.clone());
            }
            pw
        }
    };
    let (p, w) = (&pw.0, &pw.1);
    isostate_globe::progress::say("the played area");
    let out = lay_flat(seed, p, w, at)?;
    isostate_globe::progress::say("made");
    Ok(out)
}

/// The region of a worn planet laid flat on the core's grid: where the game
/// puts it (`at` None) or with its middle at `at` (`chosen`).
fn lay_flat(seed: u64, p: &isostate_globe::Planet, w: &Worn, at: Option<(f64, f64)>) -> Result<Area, String> {
    let a = chosen(p, w, at).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let f = flat::hand_over(p, w, &a, &Frame::CORE_GLOBE);
    Ok(Area::from_flat(p, w, &f))
}

/// The grounds the region `a` of a worn planet holds and the key ones it lacks
/// (`globeland::grounds_held`, `key_grounds_lacking`), as a game begun there
/// under the game's rules would find them: the region laid flat and its land
/// built, a second or two, for the planet's own view to say at the pick.
pub fn grounds_of_region(seed: u64, p: &isostate_globe::Planet, w: &Worn, a: &isostate_globe::area::Area) -> (Vec<String>, Vec<&'static str>) {
    let f = flat::hand_over(p, w, a, &Frame::CORE_GLOBE);
    let area = Area::from_flat(p, w, &f);
    let P = crate::params::default_params();
    let world = super::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
    (super::grounds_held(&world), super::key_grounds_lacking(&world))
}

/// Lay the region `g` asks for (`GlobeParams::at`) flat on a planet already
/// made and worn, and keep it, with the whole planet's views beside it, as
/// `area` would have made and kept them: the planet's own view does this for
/// a region picked on its globe, so that the game begun there opens at once.
pub fn keep_region(seed: u64, g: &GlobeParams, p: &isostate_globe::Planet, w: &Worn) -> Result<(), String> {
    let a = lay_flat(seed, p, w, g.at())?;
    keep(seed, g, &a)?;
    let name = planet_name(seed, g)?;
    let _ = write_bytes(&cache_dir().join(format!("{name}.views")), &views_to_bytes(&Views::of(p, w)));
    if CACHE_DIR.lock().ok().is_some_and(|d| d.is_some()) {
        prune(&cache_dir(), PLANETS_KEPT);
    }
    Ok(())
}

// ------------------------------------------------------------------ the planet in hand

static HOLDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A planet made and worn, as it is held in hand.
pub type Whole = std::sync::Arc<(isostate_globe::Planet, Worn)>;
static IN_HAND: Mutex<Option<(String, Whole)>> = Mutex::new(None);

/// Keep the last planet made in hand, worn, from now on (the start page turns
/// it on): a region moved on it is then laid flat in a fraction of a second,
/// where making the planet again takes a minute. One planet is held at a
/// time, about a gigabyte; the commands and the tests hold none.
pub fn hold_planets(on: bool) {
    HOLDING.store(on, std::sync::atomic::Ordering::Relaxed);
    if !on && let Ok(mut h) = IN_HAND.lock() {
        *h = None;
    }
}

fn hold(name: String, pw: Whole) {
    if HOLDING.load(std::sync::atomic::Ordering::Relaxed) && let Ok(mut h) = IN_HAND.lock() {
        *h = Some((name, pw));
    }
}

fn in_hand(name: &str) -> Option<Whole> {
    IN_HAND.lock().ok()?.as_ref().filter(|(n, _)| n == name).map(|(_, pw)| pw.clone())
}

/// Whether the planet of island `seed` under the knobs `g` is held in hand,
/// so that any region of it is laid flat at once (`hold_planets`).
pub fn planet_in_hand(seed: u64, g: &GlobeParams) -> bool {
    planet_name(seed, g).is_ok_and(|n| in_hand(&n).is_some())
}

/// The planet of island `seed` under the knobs `g`, made and worn, where it is
/// in hand: the planet's own view, opened on the start page, draws the page's
/// planet and does not make it a second time.
pub fn whole_in_hand(seed: u64, g: &GlobeParams) -> Option<Whole> {
    in_hand(&planet_name(seed, g).ok()?)
}

/// Hold a planet made elsewhere (the planet's own view makes one with its
/// film) as the planet of island `seed` under the knobs `g`, where holding is
/// on (`hold_planets`), in place of any other: the page's map, Make planet and
/// Begin then lay its regions flat from it, and make nothing.
pub fn give_to_hand(seed: u64, g: &GlobeParams, whole: Whole) {
    if let Ok(name) = planet_name(seed, g) {
        hold(name, whole);
    }
}

/// One planet made at a time in a program: whoever makes one outside `area`
/// (the planet's own view) holds this while it does, so that a second ask
/// for the same planet waits and finds it in hand.
pub fn making_turn() -> std::sync::MutexGuard<'static, ()> {
    MAKING.lock().unwrap_or_else(|e| e.into_inner())
}

static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many planets this program has made here (`make_in_turn`), for a
/// measure that a planet is made once.
pub fn planets_made() -> usize {
    MADE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether any region of this planet is kept on disk, or carried, or the
/// planet is in hand: whether its whole map can be shown (`planet_map`).
pub fn planet_seen(seed: u64, g: &GlobeParams) -> bool {
    planet_map(seed, g).is_some()
}

/// The small map of the whole planet (`Area::map_rgb`, `MAP_W` by `MAP_H`),
/// from the planet in hand or from any region of it kept on disk or carried,
/// the region as the game comes first; None where none is.
pub fn planet_map(seed: u64, g: &GlobeParams) -> Option<Vec<u8>> {
    let name = planet_name(seed, g).ok()?;
    if let Some(pw) = in_hand(&name) {
        return Some(whole_map(&pw.1));
    }
    let own = cache_dir().join(format!("{name}.bin"));
    let mut paths = vec![own.clone()];
    paths.extend(carried_for(&own));
    if let Ok(list) = std::fs::read_dir(cache_dir()) {
        let mut others: Vec<PathBuf> = list.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with(&format!("{name}-")) && f.ends_with(".bin"))).collect();
        others.sort();
        paths.extend(others);
    }
    paths.iter().filter(|p| p.is_file()).find_map(|p| read(p)).map(|a| a.map_rgb)
}

/// The region's outline on the planet's small map, as `Area::outline` has it
/// (points in fractions of the map's width and height), for a region with its
/// middle at `lat`, `lon` (degrees) on a planet of `radius_km`: drawn before
/// the region is laid flat.
pub fn outline_at(lat: f64, lon: f64, radius_km: f64) -> Vec<(f32, f32)> {
    let a = isostate_globe::area::Area { lat: lat.to_radians(), lon: lon.to_radians(), ns_km: flat::AREA_NS_KM, ew_km: flat::AREA_EW_KM, radius_km };
    let (ew, ns) = (flat::AREA_EW_KM, flat::AREA_NS_KM);
    let mut out = Vec::new();
    for k in 0..=64 {
        let t = k as f64 / 16.0;
        let (x, y) = match k / 16 {
            0 => (t * ew, 0.0),
            1 => (ew, (t - 1.0) * ns),
            2 => ((3.0 - t) * ew, ns),
            _ => (0.0, (4.0 - t).max(0.0) * ns),
        };
        let q = a.point(x - ew / 2.0, ns / 2.0 - y);
        let (la, lo) = (m::asin(q[2].clamp(-1.0, 1.0)), m::atan2(q[1], q[0]));
        out.push((((lo.to_degrees() + 180.0) / 360.0) as f32, ((90.0 - la.to_degrees()) / 180.0) as f32));
    }
    out
}

/// The latitude furthest from the equator a region's middle may be on a
/// planet of `radius_km`, degrees: its frame stays a degree off the pole.
pub fn lat_limit(radius_km: f64) -> f64 {
    90.0 - (flat::AREA_NS_KM / 2.0 / radius_km).to_degrees() - 1.0
}

/// The least share of a region that is land, and the least that is sea:
/// half land, as the game's own search asks (`area::best`), and some sea, so
/// that a ship can come in (landfall's harbour, the trade with the world).
pub const REGION_LAND: f64 = 0.5;
pub const REGION_SEA: f64 = 0.02;

/// The played area of the worn planet: where the game puts it (`at` None:
/// `flat::played`, the area that crosses the most climates), or with its
/// middle at `at` (degrees north and east), its latitude kept off the poles
/// (`lat_limit`) and, where the region there is less than `REGION_LAND` land
/// or `REGION_SEA` sea, moved to the nearest middle on the search's own
/// lattice (`area::best`: every 2 degrees of latitude, about every 12 km of
/// longitude) where it is both. Shares are read at points 8 km apart, the
/// ground as the search reads it (ice on it counted as land). None where no
/// place on the planet will do.
pub fn chosen(p: &isostate_globe::Planet, w: &Worn, at: Option<(f64, f64)>) -> Option<isostate_globe::area::Area> {
    let Some(at) = at else {
        return flat::played(p, w).map(|(a, _)| a);
    };
    let land = |q: isostate_globe::grid::V3| {
        let c = w.grid.cell_of(q);
        w.height_m[c] + w.ice(c) > 0.0
    };
    chosen_by(&land, w.climate.grid.radius_km, at)
}

/// `chosen` for a region put at `at`, the land read by `land` (whether a
/// point of the sphere is land, ice counted as land) on a planet of
/// `radius_km`: the planet's own view runs it on the land it keeps, so that
/// the region it outlines is the one the game will play.
pub fn chosen_by(land: &dyn Fn(isostate_globe::grid::V3) -> bool, radius_km: f64, at: (f64, f64)) -> Option<isostate_globe::area::Area> {
    use isostate_globe::area::Area as Frame;
    let (lat, lon) = at;
    let r = radius_km;
    let frame = |la: f64, lo: f64| Frame { lat: la.to_radians(), lon: lo.to_radians(), ns_km: flat::AREA_NS_KM, ew_km: flat::AREA_EW_KM, radius_km: r };
    let land_share = |a: &Frame| {
        let pts = a.lattice(8.0);
        let on = pts.iter().filter(|&&(_, _, q)| land(q));
        on.count() as f64 / pts.len().max(1) as f64
    };
    let fits = |a: &Frame| {
        let l = land_share(a);
        l >= REGION_LAND && l <= 1.0 - REGION_SEA
    };
    let lim = lat_limit(r);
    let (lat, lon) = (lat.clamp(-lim, lim), if (-180.0..=180.0).contains(&lon) { lon } else { (lon + 180.0).rem_euclid(360.0) - 180.0 });
    let asked = frame(lat, lon);
    if fits(&asked) {
        return Some(asked);
    }
    // the search's lattice, nearest first along the planet's surface
    let mut tries = Vec::new();
    let mut la = -lim;
    while la <= lim {
        let k = ((std::f64::consts::TAU * r * m::cos(la.to_radians())) / 12.0).round().max(1.0) as usize;
        for i in 0..k {
            tries.push((la, -180.0 + i as f64 * 360.0 / k as f64));
        }
        la += 2.0;
    }
    let apart = |a: (f64, f64)| {
        let (p1, p2, dl) = (lat.to_radians(), a.0.to_radians(), (a.1 - lon).to_radians());
        m::acos((m::sin(p1) * m::sin(p2) + m::cos(p1) * m::cos(p2) * m::cos(dl)).clamp(-1.0, 1.0))
    };
    let mut by: Vec<(f64, usize)> = tries.iter().enumerate().map(|(k, &t)| (apart(t), k)).collect();
    by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    by.into_iter().map(|(_, k)| frame(tries[k].0, tries[k].1)).find(|a| fits(a))
}

/// The whole planet seen three ways, for the start page's map of it: on the
/// small map's pixels (`MAP_W` by `MAP_H`, longitude across, latitude down),
/// whether each is land, its climate's class (`Koppen as u8`, which
/// `biome_colour` reads), and its coal within 300 m of the worn ground (0 to
/// 255, as `Area::coal` grades it). Made with the planet and kept beside its
/// regions (`planet-7-873c31272021cc03.views`, 86 KB), and carried with the
/// release's planet.
#[derive(Clone, Debug, PartialEq)]
pub struct Views {
    pub land: Vec<u8>,
    pub koppen: Vec<u8>,
    pub coal: Vec<u8>,
}

impl Views {
    pub fn of(p: &isostate_globe::Planet, w: &Worn) -> Views {
        use isostate_globe::grid::from_lat_lon;
        let n = MAP_W * MAP_H;
        let mut v = Views { land: vec![0; n], koppen: vec![0; n], coal: vec![0; n] };
        for py in 0..MAP_H {
            let lat = (90.0 - (py as f64 + 0.5) * 180.0 / MAP_H as f64).to_radians();
            for px in 0..MAP_W {
                let lon = (-180.0 + (px as f64 + 0.5) * 360.0 / MAP_W as f64).to_radians();
                let (q, i) = (from_lat_lon(lat, lon), py * MAP_W + px);
                let c = w.grid.cell_of(q);
                v.koppen[i] = w.climate.koppen[w.climate.grid.cell_of(q)] as u8;
                if !w.sea[c] {
                    v.land[i] = 1;
                    v.coal[i] = w.within(p, c, isostate_globe::rock::Rich::Coal, isostate_globe::rock::NEAR_M as f32);
                }
            }
        }
        v
    }
}

const VIEWS_MAGIC: &[u8; 8] = b"ISVIEWS\0";

/// The views as bytes, with a checksum at the end.
pub fn views_to_bytes(v: &Views) -> Vec<u8> {
    let mut o = Out(VIEWS_MAGIC.to_vec());
    for x in [FORMAT as u64, MAP_W as u64, MAP_H as u64] {
        o.u64(x);
    }
    for b in [&v.land, &v.koppen, &v.coal] {
        o.bytes(b);
    }
    let sum = fnv(&o.0, FNV0);
    o.u64(sum);
    o.0
}

/// The views read back; None if the bytes are not whole views of this format.
pub fn views_from_bytes(b: &[u8]) -> Option<Views> {
    let (body, sum) = b.split_at(b.len().checked_sub(8)?);
    if fnv(body, FNV0) != u64::from_le_bytes(sum.try_into().ok()?) || !body.starts_with(VIEWS_MAGIC) {
        return None;
    }
    let mut i = In(&body[8..]);
    if (i.u64()?, i.u64()?, i.u64()?) != (FORMAT as u64, MAP_W as u64, MAP_H as u64) {
        return None;
    }
    let v = Views { land: i.bytes()?, koppen: i.bytes()?, coal: i.bytes()? };
    [&v.land, &v.koppen, &v.coal].iter().all(|x| x.len() == MAP_W * MAP_H).then_some(v)
}

/// The views of the planet of island `seed` under the knobs `g`: kept beside
/// its regions, else carried by the release, else from the planet in hand;
/// None where none is (a planet kept by a build before them).
pub fn planet_views(seed: u64, g: &GlobeParams) -> Option<Views> {
    let name = planet_name(seed, g).ok()?;
    let own = cache_dir().join(format!("{name}.views"));
    let kept = [Some(own.clone()), carried_for(&own)].into_iter().flatten().find_map(|p| views_from_bytes(&std::fs::read(p).ok()?));
    kept.or_else(|| in_hand(&name).map(|pw| Views::of(&pw.0, &pw.1)))
}

/// Make the planet of island `seed` under the knobs `g` as `make` does, with
/// its views: the area as the game comes and the views, each as bytes with
/// the name of the file it is kept in (what a release carries).
pub fn make_carried(seed: u64, g: &GlobeParams) -> Result<[(String, Vec<u8>); 2], String> {
    let s = g.settings()?;
    let p = isostate_globe::make(seed, &s);
    let w = isostate_globe::wear(&p);
    let a = chosen(&p, &w, None).ok_or_else(|| format!("planet {seed} has no area of 240 by 168 km that is half land"))?;
    let area = Area::from_flat(&p, &w, &flat::hand_over(&p, &w, &a, &Frame::CORE_GLOBE));
    let name = planet_name(seed, &GlobeParams { lat: None, lon: None, ..g.clone() })?;
    Ok([(format!("{name}.bin"), to_bytes(&area)), (format!("{name}.views"), views_to_bytes(&Views::of(&p, &w)))])
}

/// The whole planet's small map, by height, as `Area::from_flat` draws it.
fn whole_map(w: &Worn) -> Vec<u8> {
    use isostate_globe::grid::from_lat_lon;
    let mut map_rgb = Vec::with_capacity(MAP_W * MAP_H * 3);
    for py in 0..MAP_H {
        let lat = (90.0 - (py as f64 + 0.5) * 180.0 / MAP_H as f64).to_radians();
        for px in 0..MAP_W {
            let lon = (-180.0 + (px as f64 + 0.5) * 360.0 / MAP_W as f64).to_radians();
            let c = w.grid.cell_of(from_lat_lon(lat, lon));
            let rgb = if w.ice(c) > 1.0 {
                [236.0, 240.0, 244.0]
            } else if w.sea[c] {
                isostate_globe::picture::height_colour(w.height_m[c].min(-1.0) as f64)
            } else {
                isostate_globe::picture::height_colour(w.height_m[c].max(1.0) as f64)
            };
            map_rgb.extend(rgb.iter().map(|&v| v.clamp(0.0, 255.0) as u8));
        }
    }
    map_rgb
}

struct Out(Vec<u8>);

impl Out {
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.u64(v.len() as u64);
        self.0.extend_from_slice(v);
    }
    fn f32s(&mut self, v: &[f32]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_bits().to_le_bytes());
        }
    }
    fn u32s(&mut self, v: &[u32]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    fn f64s(&mut self, v: &[f64]) {
        self.u64(v.len() as u64);
        for x in v {
            self.0.extend_from_slice(&x.to_bits().to_le_bytes());
        }
    }
    fn months(&mut self, v: &[[f32; 12]]) {
        self.f32s(&v.iter().flatten().copied().collect::<Vec<f32>>());
    }
    fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
}

struct In<'a>(&'a [u8]);

impl In<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_bits(self.u64()?))
    }
    fn len(&mut self, size: usize) -> Option<usize> {
        let n = self.u64()? as usize;
        if n.checked_mul(size)? > self.0.len() { None } else { Some(n) }
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let n = self.len(1)?;
        Some(self.take(n)?.to_vec())
    }
    fn f32s(&mut self) -> Option<Vec<f32>> {
        let n = self.len(4)?;
        Some(self.take(4 * n)?.chunks_exact(4).map(|b| f32::from_bits(u32::from_le_bytes(b.try_into().unwrap()))).collect())
    }
    fn u32s(&mut self) -> Option<Vec<u32>> {
        let n = self.len(4)?;
        Some(self.take(4 * n)?.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect())
    }
    fn f64s(&mut self) -> Option<Vec<f64>> {
        let n = self.len(8)?;
        Some(self.take(8 * n)?.chunks_exact(8).map(|b| f64::from_bits(u64::from_le_bytes(b.try_into().unwrap()))).collect())
    }
    fn months(&mut self) -> Option<Vec<[f32; 12]>> {
        let v = self.f32s()?;
        if v.len() % 12 != 0 {
            return None;
        }
        Some(v.chunks_exact(12).map(|m| m.try_into().unwrap()).collect())
    }
    fn text(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?).ok()
    }
}

const MAGIC: &[u8; 8] = b"ISGLOBE\0";

/// The area as bytes: every number to the bit, and a checksum at the end.
pub fn to_bytes(a: &Area) -> Vec<u8> {
    let mut o = Out(MAGIC.to_vec());
    o.u64(FORMAT as u64);
    for v in [a.w, a.h, a.fine, a.map_w, a.map_h] {
        o.u64(v as u64);
    }
    for v in [a.lat_deg, a.lon_deg, a.radius_km, a.wind.0, a.wind.1] {
        o.f64(v);
    }
    o.bytes(&a.sea.iter().map(|&b| b as u8).collect::<Vec<u8>>());
    o.f32s(&a.ground_m);
    o.f32s(&a.laid_m);
    o.f32s(&a.ice_m);
    o.bytes(&a.rock);
    o.u64(a.kinds.len() as u64);
    for (name, ground) in &a.kinds {
        o.text(name);
        o.text(ground);
    }
    o.u32s(&a.dep_first);
    o.bytes(&a.deposits.iter().map(|d| d.ty).collect::<Vec<u8>>());
    o.f32s(&a.deposits.iter().map(|d| d.x).collect::<Vec<f32>>());
    o.f32s(&a.deposits.iter().map(|d| d.top_m).collect::<Vec<f32>>());
    o.f32s(&a.deposits.iter().map(|d| d.shown).collect::<Vec<f32>>());
    o.u32s(&a.rcv);
    o.bytes(&a.end);
    o.u32s(&a.order);
    o.f64s(&a.surface_m);
    o.f32s(&a.q);
    o.f32s(&a.area_km2);
    o.u32s(&a.lake);
    o.u64(a.lakes.len() as u64);
    for l in &a.lakes {
        for v in [l.level_m, l.area_km2, l.depth_m, l.outflow] {
            o.f64(v);
        }
        o.f32s(&[l.x, l.y]);
        o.u32s(&[l.outlet, l.salt as u32]);
    }
    o.u32s(&a.inflow.iter().map(|i| i.0).collect::<Vec<u32>>());
    o.f32s(&a.inflow.iter().map(|i| i.1).collect::<Vec<f32>>());
    o.months(&a.months.temp_c);
    o.months(&a.months.rain_mm);
    o.months(&a.months.runoff_mm);
    o.bytes(&a.months.koppen);
    o.f32s(&a.months.lat_deg);
    o.bytes(&a.map_rgb);
    o.f32s(&a.outline.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<f32>>());
    o.u64(a.faults.len() as u64);
    for f in &a.faults {
        o.text(f);
    }
    let sum = fnv(&o.0, FNV0);
    o.u64(sum);
    o.0
}

/// An area read back from `to_bytes`, or None where the bytes are not one
/// (another format, cut short, the checksum wrong).
pub fn from_bytes(b: &[u8]) -> Option<Area> {
    if b.len() < MAGIC.len() + 16 || &b[..8] != MAGIC {
        return None;
    }
    let (body, sum) = b.split_at(b.len() - 8);
    if fnv(body, FNV0) != u64::from_le_bytes(sum.try_into().ok()?) {
        return None;
    }
    let mut i = In(&body[8..]);
    if i.u64()? != FORMAT as u64 {
        return None;
    }
    let (w, h, fine, map_w, map_h) = (i.u64()? as usize, i.u64()? as usize, i.u64()? as usize, i.u64()? as usize, i.u64()? as usize);
    let (lat_deg, lon_deg, radius_km, wx, wy) = (i.f64()?, i.f64()?, i.f64()?, i.f64()?, i.f64()?);
    let sea = i.bytes()?.into_iter().map(|b| b != 0).collect();
    let (ground_m, laid_m, ice_m) = (i.f32s()?, i.f32s()?, i.f32s()?);
    let rock = i.bytes()?;
    let nk = i.u64()? as usize;
    let mut kinds = Vec::new();
    for _ in 0..nk.min(10_000) {
        let (name, kept) = (i.text()?, i.text()?);
        // a type's ground is the table's of today (data/deposits.toml), so that grounds gathered
        // otherwise need no planet made again; the kept one where the table no longer has the type
        let ground = isostate_matter::crust::deposit_types().iter().find(|t| t.name == name).map_or(kept, |t| t.ground.clone());
        kinds.push((name, ground));
    }
    let dep_first = i.u32s()?;
    let (ty, x, top_m, shown) = (i.bytes()?, i.f32s()?, i.f32s()?, i.f32s()?);
    if [x.len(), top_m.len(), shown.len()].iter().any(|&l| l != ty.len()) || dep_first.last().is_none_or(|&l| l as usize != ty.len()) {
        return None;
    }
    let deposits = (0..ty.len()).map(|j| NodeDeposit { ty: ty[j], x: x[j], top_m: top_m[j], shown: shown[j] }).collect();
    let rcv = i.u32s()?;
    let end = i.bytes()?;
    let order = i.u32s()?;
    let surface_m = i.f64s()?;
    let (q, area_km2) = (i.f32s()?, i.f32s()?);
    let lake = i.u32s()?;
    let nl = i.u64()? as usize;
    let mut lakes = Vec::new();
    for _ in 0..nl {
        let (level_m, area_km2, depth_m, outflow) = (i.f64()?, i.f64()?, i.f64()?, i.f64()?);
        let xy = i.f32s()?;
        let os = i.u32s()?;
        if xy.len() != 2 || os.len() != 2 {
            return None;
        }
        lakes.push(AreaLake { level_m, area_km2, depth_m, x: xy[0], y: xy[1], outlet: os[0], outflow, salt: os[1] != 0 });
    }
    let (inn, inq) = (i.u32s()?, i.f32s()?);
    let months = Months { w, h, temp_c: i.months()?, rain_mm: i.months()?, runoff_mm: i.months()?, koppen: i.bytes()?, lat_deg: i.f32s()? };
    let map_rgb = i.bytes()?;
    let ol = i.f32s()?;
    let nf = i.u64()? as usize;
    let mut faults = Vec::new();
    for _ in 0..nf.min(10_000) {
        faults.push(i.text()?);
    }
    let a = Area {
        w,
        h,
        fine,
        sea,
        ground_m,
        laid_m,
        ice_m,
        rock,
        kinds,
        dep_first,
        deposits,
        rcv,
        end,
        order,
        surface_m,
        q,
        area_km2,
        lake,
        lakes,
        inflow: inn.into_iter().zip(inq).collect(),
        months,
        lat_deg,
        lon_deg,
        radius_km,
        wind: (wx, wy),
        map_w,
        map_h,
        map_rgb,
        outline: ol.chunks_exact(2).map(|p| (p[0], p[1])).collect(),
        faults,
    };
    // every array the length its grid says
    let (n, cells) = (a.fw() * a.fh(), w * h);
    let nodes_ok = [a.sea.len(), a.ground_m.len(), a.laid_m.len(), a.ice_m.len(), a.rock.len(), a.dep_first.len() - 1, a.rcv.len(), a.end.len(), a.surface_m.len(), a.q.len(), a.area_km2.len(), a.lake.len()].iter().all(|&l| l == n);
    let cells_ok = [a.months.temp_c.len(), a.months.rain_mm.len(), a.months.runoff_mm.len(), a.months.koppen.len(), a.months.lat_deg.len()].iter().all(|&l| l == cells);
    (nodes_ok && cells_ok && a.map_rgb.len() == map_w * map_h * 3).then_some(a)
}

fn read(path: &Path) -> Option<Area> {
    from_bytes(&std::fs::read(path).ok()?)
}

fn write(path: &Path, a: &Area) -> std::io::Result<()> {
    write_bytes(path, &to_bytes(a))
}

fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // written beside and then put in place, so that a reader never finds half a file
    let tmp = path.with_extension(format!("part{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    // (on Windows a file just written may be held for a moment by whatever scans new files,
    // and the move is then refused: seen once in thirty-two planets. Tried again for two seconds.)
    let mut tries = 0;
    loop {
        match std::fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) if tries >= 20 => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
            Err(_) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The planets' lock is one a planet: a turn at one planet does not hold
    /// up another's, a second program at the same planet waits until the
    /// first has done, and the lock's file is no kept planet (pruning counts
    /// `planet-*.bin`).
    #[test]
    fn a_turn_is_one_a_planet() {
        let dir = std::env::temp_dir().join(format!("isostate-turn-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (one, two) = (dir.join("planet-1-00000000000000aa.bin"), dir.join("planet-2-00000000000000bb.bin"));
        let first = Turn::take(&one);
        assert_eq!(first.0, Some(dir.join("planet-1-00000000000000aa.making")));
        assert!(first.0.as_ref().unwrap().is_file());
        // another planet's turn is free while the first is held (it would wait for ever if the
        // lock were the folder's)
        let other = Turn::take(&two);
        assert_eq!(other.0, Some(dir.join("planet-2-00000000000000bb.making")));
        // the same planet's turn waits, and comes when the first is given up
        let got = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let h = s.spawn(|| {
                let t = Turn::take(&one);
                got.store(true, std::sync::atomic::Ordering::SeqCst);
                t.0.is_some()
            });
            std::thread::sleep(std::time::Duration::from_millis(700));
            assert!(!got.load(std::sync::atomic::Ordering::SeqCst), "two programs held the same planet's turn");
            drop(first);
            assert!(h.join().unwrap(), "the turn came once the first maker had done");
        });
        // a turn given up leaves nothing behind, and a lock is not counted as a kept planet
        assert!(!dir.join("planet-1-00000000000000aa.making").exists());
        assert_eq!(prune(&dir, 0), 0, "pruning took a lock for a planet");
        assert!(other.0.as_ref().unwrap().is_file());
        // once the planet is kept, a program that finds another's lock does not wait for it
        std::fs::write(&two, b"kept").unwrap();
        assert!(Turn::take(&two).0.is_none());
        drop(other);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A lock's file left by a program that quit or died while it made its planet is no lock:
    /// the system let its lock go with the program, and the next to want the planet takes it at
    /// once (it waited ten minutes until 18 December 2026).
    #[test]
    fn a_lock_left_behind_is_taken_at_once() {
        let dir = std::env::temp_dir().join(format!("isostate-turn-left-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let planet = dir.join("planet-3-00000000000000cc.bin");
        std::fs::write(turn_file(&planet), b"4242\n").unwrap();
        let t0 = std::time::Instant::now();
        let t = Turn::take(&planet);
        assert!(t.0.is_some() && t0.elapsed().as_secs_f32() < 1.0, "{:?} after {:?}", t.0, t0.elapsed());
        drop(t);
        assert!(!turn_file(&planet).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A carried planet is found by its kept file's own name and no other:
    /// one made under another version, format or setting has another name,
    /// and is not found.
    #[test]
    fn a_carried_planet_is_found_by_its_name() {
        let dir = std::env::temp_dir().join(format!("isostate-carried-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (kept, carry) = (dir.join("kept"), dir.join("carried"));
        std::fs::create_dir_all(&carry).unwrap();
        std::fs::write(carry.join("planet-7-00000000000000aa.bin"), b"carried").unwrap();
        assert_eq!(carried(&kept.join("planet-7-00000000000000aa.bin"), Some(&carry)), Some(carry.join("planet-7-00000000000000aa.bin")));
        assert_eq!(carried(&kept.join("planet-7-00000000000000ab.bin"), Some(&carry)), None, "a planet of another key was taken for this one");
        assert_eq!(carried(&kept.join("planet-8-00000000000000aa.bin"), Some(&carry)), None);
        assert_eq!(carried(&kept.join("planet-7-00000000000000aa.bin"), None), None);
        // and what is carried is no planet until it reads as one
        assert!(read(&carry.join("planet-7-00000000000000aa.bin")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Months { w, h, temp_c, rain_mm, runoff_mm, koppen, lat_deg });
