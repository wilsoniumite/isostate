//! What the page of planets works with: the planet on show, its settings, the making of a
//! new one on a thread of its own, the ages that can be pulled back and forth, and the
//! outline of a region on it.

use crate::ages::{AgesFilm, Cast};
use crate::camera::FIELD;
use crate::keys::Down;
use crate::later::{Come, Later, take};
use base::*;
use facts::Catalogue;
use game::{KeptPlanet, Shelf};
use planet::{Glimpse, LatLon, Planet, Region, RegionCard, Settings, Size, Watch};
use scene::ball::{self, Ball, BallEye, BallLayer};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What the page can show of a planet, today or in any of its ages. The ores follow, one
/// for each that is in the ground.
pub(crate) const LAYERS: [(BallLayer, &str); 9] = [
    (BallLayer::Ground, "planet.layer.ground"),
    (BallLayer::Height, "planet.layer.height"),
    (BallLayer::Climate, "planet.layer.climate"),
    (BallLayer::Rock, "planet.layer.rock"),
    (BallLayer::Rivers, "planet.layer.rivers"),
    (BallLayer::Plates, "planet.layer.plates"),
    (BallLayer::CrustAge, "planet.layer.crust_age"),
    (BallLayer::Ice, "planet.layer.ice"),
    (BallLayer::Swamps, "planet.layer.swamps"),
];

/// Settings that come with the game, each good for another kind of game (design page 18).
/// What is not named stays as usual.
pub(crate) const PRESETS: [(&str, &[(&str, f64)]); 7] = [
    ("planet.preset.middling", &[]),
    ("planet.preset.lakes", &[("ice_ages", 2.0), ("ice_cycles", 7.0), ("deep_time", 2.2), ("rain", 1.5), ("wear", 0.7)]),
    ("planet.preset.mountains", &[("young_ranges", 1.8), ("plate_speed", 1.8), ("stiff_crust", 0.7), ("land", 0.45)]),
    ("planet.preset.rivers", &[("continents", 0.62), ("land", 0.5), ("rain", 1.5), ("river_load", 1.8), ("wandering_rivers", 1.8), ("plates", 5.0)]),
    ("planet.preset.islands", &[("land", 0.2), ("islands", 2.4), ("hotspots", 2.5), ("plates", 14.0), ("sea_fall_m", 220.0)]),
    ("planet.preset.table_land", &[("land", 0.88), ("rain", 1.4), ("hotspots", 2.0)]),
    ("planet.preset.on_its_side", &[("axial_tilt", 3.6)]),
];

/// A planet that comes with the game: chosen by looking at many, each good for another kind of
/// game. Only its number and its settings are carried, for a whole planet weighs as much as a
/// long film: it is made when it is first wanted, before the player's eyes, and then lies on
/// the shelf. A copy of the game that has them made beside it (see `packing/`) opens them at once.
pub(crate) struct Ready {
    /// Its name and two sentences stand under `planet.ready.<key>`.
    pub key: &'static str,
    pub seed: u64,
    pub set: &'static [(&'static str, f64)],
    pub picture: &'static [u8],
}

impl Ready {
    pub fn settings(&self) -> Settings {
        let mut out = Settings { seed: self.seed, ..Settings::default() };
        for (name, value) in self.set {
            if let Some(k) = planet::knobs().iter().find(|k| k.name == *name) { (k.set)(&mut out, *value); }
        }
        out
    }
}

macro_rules! ready {
    ($($key:literal $seed:literal $set:expr;)*) => {
        pub(crate) const READY: &[Ready] = &[$(Ready { key: $key, seed: $seed, set: $set, picture: include_bytes!(concat!("../../../assets/planets/", $key, ".png")) }),*];
    };
}
include!("ready.rs");

/// Between the thread that makes and the page that shows.
#[derive(Default)]
pub(crate) struct Watching {
    said: Mutex<Option<(Said, f32)>>,
    glimpse: Mutex<Option<Arc<Glimpse>>>,
    stop: AtomicBool,
}

fn open<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

impl Watch for Watching {
    fn stage(&self, said: Said, share: f32) { *open(&self.said) = Some((said, share)); }
    fn look(&self, view: Arc<Glimpse>) { *open(&self.glimpse) = Some(view); }
    fn stop(&self) -> bool { self.stop.load(Ordering::Relaxed) }
}

pub(crate) struct Making {
    pub watch: Arc<Watching>,
    done: Later<Planet>,
    /// Only to see what the settings do: a coarse net, made in seconds.
    pub trial: bool,
}

impl Making {
    pub fn stop(&self) { self.watch.stop.store(true, Ordering::Relaxed); }
    pub fn stopping(&self) -> bool { self.watch.stop.load(Ordering::Relaxed) }
    pub fn said(&self) -> Option<(Said, f32)> { open(&self.watch.said).clone() }
}

/// What is drawn: when any of this changes, the ball is made anew.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn { planet: usize, age: Option<usize>, layer: BallLayer, heights: f32, flat: bool, month: i32 }

/// What one gets with a region, and what will never be made there.
pub(crate) struct OfRegion { pub card: RegionCard, pub never: Vec<(GoodId, Said)> }

/// How the region came to lie where it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Came {
    /// The game looked for it.
    Offered,
    /// The player put it down, or moved it, as large as one that is offered.
    Put,
    /// Drawn or stretched: as large as the player wanted it.
    Drawn,
}

/// What the pointer has taken hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hold {
    Ball,
    /// The region as a whole, from this place on it.
    Region { from: [f64; 2] },
    /// Its edges: west or east (-1, 0, 1), south or north.
    Edge { x: i8, y: i8 },
    /// A new one is drawn from this corner.
    Corner { at: LatLon },
}

pub(crate) struct Globe {
    pub kept: Vec<KeptPlanet>,
    pub planet: Option<Arc<Planet>>,
    pub path: Option<PathBuf>,
    pub settings: Settings,
    pub name: String,
    pub making: Option<Making>,
    /// Asked for while another was being made: to be begun when that one has stopped, on a
    /// coarse net if true.
    pub next: Option<bool>,
    glimpse_shown: usize,
    opening: Option<Later<Result<Planet, base::keep::Unreadable>>>,
    keeping: Option<Later<Result<(PathBuf, Arc<Planet>), base::keep::Unreadable>>>,
    pub trouble: Option<String>,
    /// Under this name it goes on the shelf by itself when it is made: one that came with the game.
    pub keep_as: Option<String>,
    /// One of those was asked for before the physics were there.
    pub wanted: Option<usize>,
    /// It has just been kept, and has no picture yet beside its file.
    pub wants_picture: bool,

    pub age: Option<usize>,
    /// Its past goes by as a film.
    pub film: Option<AgesFilm>,
    pub layer: BallLayer,
    pub flat: bool,
    pub heights: f32,
    pub month: f32,
    pub eye: BallEye,
    /// Where the eye is on its way to.
    pub to: BallEye,
    ball: Option<Arc<Ball>>,
    drawn: Option<Drawn>,
    coming: Option<(Drawn, Later<Ball>)>,

    pub region: Option<Region>,
    pub came: Came,
    /// Of this size a region is offered or put down.
    pub size: Size,
    pub of_region: Option<OfRegion>,
    asked_region: Option<Region>,
    region_coming: Option<Later<OfRegion>>,
    offer_coming: Option<Later<Region>>,
    /// Does the planet turn to the region that is on its way? To one that is offered, and
    /// not to one that the player has just pointed at.
    turns: bool,
    offered: bool,
    pub place: Option<planet::Place>,
    pub hold: Option<Hold>,
    region_moved: f64,
}

impl Globe {
    pub fn new(kept: Vec<KeptPlanet>) -> Globe {
        let settings = Settings::default();
        let eye = BallEye { at: LatLon { lat: 20.0, lon: 0.0 }, far_km: settings.radius_km * 3.4, flat: false, month: 6.0 };
        Globe {
            kept,
            planet: None,
            path: None,
            settings,
            name: String::new(),
            making: None,
            next: None,
            glimpse_shown: 0,
            opening: None,
            keeping: None,
            trouble: None,
            keep_as: None,
            wanted: None,
            wants_picture: false,
            age: None,
            film: None,
            layer: BallLayer::Ground,
            flat: false,
            heights: 4.0,
            month: 6.0,
            eye,
            to: eye,
            ball: None,
            drawn: None,
            coming: None,
            region: None,
            came: Came::Offered,
            size: Size::Usual,
            of_region: None,
            asked_region: None,
            region_coming: None,
            offer_coming: None,
            turns: true,
            offered: false,
            place: None,
            hold: None,
            region_moved: 0.0,
        }
    }

    pub fn radius_km(&self) -> f64 { self.planet.as_ref().map_or(self.settings.radius_km, |p| p.settings.radius_km) }
    pub fn shown(&self) -> Option<(&Arc<Ball>, BallEye)> { self.ball.as_ref().map(|b| (b, self.eye)) }
    pub fn busy(&self) -> bool { self.next.is_some() || self.making.is_some() || self.opening.is_some() || self.keeping.is_some() }
    /// Nothing stands in the way of the next one that was asked for.
    pub fn is_free(&self) -> bool { self.making.is_none() && self.opening.is_none() && self.keeping.is_none() }
    /// Is this how the planet is set, whatever its number and however fine it is?
    pub fn is_set_as(&self, turned: &[(&str, f64)]) -> bool {
        let usual = Settings::default();
        planet::knobs().iter().filter(|k| k.name != "spacing_km").all(|k| {
            let wants = turned.iter().find(|t| t.0 == k.name).map_or_else(|| (k.get)(&usual), |t| t.1);
            ((k.get)(&self.settings) - wants).abs() <= (k.hi - k.lo) * 1e-6
        })
    }
    /// The planet on show was made on a coarse net, and its settings ask for a finer one.
    pub fn is_trial(&self) -> bool { self.planet.as_ref().is_some_and(|p| p.settings.spacing_km > self.settings.spacing_km && Settings { spacing_km: p.settings.spacing_km, ..self.settings.clone() } == p.settings) }
    pub fn opening(&self) -> bool { self.opening.is_some() }
    pub fn keeping(&self) -> bool { self.keeping.is_some() }
    pub fn waits(&self) -> bool { self.busy() || self.film.is_some() || self.coming.is_some() || self.reckoning() }
    pub fn reckoning(&self) -> bool { self.region_coming.is_some() || self.offer_coming.is_some() }

    // ---------------------------------------------------------------- making

    /// A new number, and the settings as they stand.
    pub fn new_number(&mut self, seed: u64) {
        self.settings.seed = seed;
        self.name.clear();
        self.keep_as = None;
    }

    pub fn make(&mut self, facts: &Arc<Catalogue>, trial: bool) {
        if self.busy() { return; }
        let mut settings = self.settings.clone();
        if trial { settings.spacing_km = settings.spacing_km.max(2.4); }
        let facts = facts.clone();
        // A change to what lies in the ground alone keeps the land.
        let before = self.planet.clone().filter(|p| !trial && only_ground_differs(&p.settings, &settings) && !p.ages.is_empty());
        self.start(trial, move |watch| match before {
            Some(p) => planet::remake(&p, p.ages.len() - 1, &settings, &facts, watch),
            None => planet::make(&settings, &facts::Here::default(), &facts, watch),
        });
    }

    /// Takes the making up again from the end of an age, with the settings as they stand now.
    pub fn remake(&mut self, facts: &Arc<Catalogue>, age: usize) {
        if self.busy() { return; }
        let Some(before) = self.planet.clone() else { return };
        let (settings, facts) = (self.settings.clone(), facts.clone());
        self.start(false, move |watch| planet::remake(&before, age, &settings, &facts, watch));
    }

    fn start(&mut self, trial: bool, work: impl FnOnce(&Watching) -> Planet + Send + 'static) {
        let watch = Arc::new(Watching::default());
        let theirs = watch.clone();
        self.making = Some(Making { watch, done: Later::start(move || work(&theirs)), trial });
        self.glimpse_shown = 0;
        self.age = None;
        self.film = None;
        // What is on the shelf is another one.
        self.path = None;
        self.trouble = None;
        self.clear_region();
        self.place = None;
    }

    /// One of the planets that come with the game: from the shelf if it is there, and else made.
    /// True if it has to be made.
    pub fn ready(&mut self, which: &Ready, name: String, shelf: &Shelf) -> bool {
        if self.busy() && self.opening.is_some() { return false; }
        let there = shelf.planets().into_iter().find(|p| p.name == name && p.seed == which.seed);
        self.settings = which.settings();
        self.name = name.clone();
        self.trouble = None;
        if let Some(p) = there { self.keep_as = None; self.open(p.path, shelf); return false; }
        self.keep_as = Some(name);
        true
    }

    pub fn open(&mut self, path: PathBuf, shelf: &Shelf) {
        if self.busy() { return; }
        let shelf = Shelf { folder: shelf.folder.clone() };
        self.path = Some(path.clone());
        self.opening = Some(Later::start(move || shelf.planet(&path)));
    }

    /// Puts it on the shelf under a name. A changed planet is kept beside the old one.
    pub fn keep(&mut self, name: String, shelf: &Shelf) {
        if self.busy() { return; }
        let Some(planet) = self.planet.clone() else { return };
        let shelf = Shelf { folder: shelf.folder.clone() };
        self.keeping = Some(Later::start(move || {
            let mut planet = (*planet).clone();
            planet.name = name;
            let path = shelf.keep_planet(&planet)?;
            Ok((path, Arc::new(planet)))
        }));
    }

    pub fn put_on_show(&mut self, planet: Arc<Planet>) {
        // Where another has been asked for meanwhile, the settings are already those of that one.
        if self.next.is_none() { self.settings = planet.settings.clone(); }
        self.name = planet.name.clone();
        self.age = None;
        self.film = None;
        self.planet = Some(planet);
        self.drawn = None;
        self.offered = false;
        self.clear_region();
    }

    /// Takes in what other threads have done. True if there is something new to see.
    pub fn take_in(&mut self, facts: Option<&Arc<Catalogue>>, clock: f64) -> bool {
        let mut new = false;
        if let Some(making) = &self.making {
            match making.done.come() {
                Come::NotYet => {}
                Come::Here(planet) => {
                    let trial = making.trial;
                    self.making = None;
                    let wanted = self.settings.clone();
                    self.path = None;
                    self.put_on_show(Arc::new(planet));
                    // A trial keeps the detail that was asked for, for when it is made in earnest.
                    if trial { self.settings = wanted; }
                    new = true;
                }
                Come::Never => {
                    self.making = None;
                    self.trouble = Some(String::from("planet.trouble.making"));
                    new = true;
                }
            }
        }
        if let Some(opened) = take(&mut self.opening) {
            match opened {
                Ok(planet) => self.put_on_show(Arc::new(planet)),
                Err(_) => self.trouble = Some(String::from("planet.trouble.opening")),
            }
            new = true;
        }
        if let Some(kept) = take(&mut self.keeping) {
            match kept {
                Ok((path, planet)) => {
                    self.name = planet.name.clone();
                    self.planet = Some(planet);
                    self.path = Some(path);
                    self.wants_picture = true;
                    // The page asks the shelf again.
                    self.kept.clear();
                }
                Err(_) => self.trouble = Some(String::from("planet.trouble.keeping")),
            }
            new = true;
        }
        new |= self.draw_ball();
        if let Some(facts) = facts { new |= self.look_at_region(facts, clock); }
        new
    }

    // ---------------------------------------------------------------- its past as a film

    /// Plays the past from the age on show, and from its beginning if that is today. Or stops there.
    pub fn play_ages(&mut self) {
        if let Some(film) = self.film.take() {
            // Where it stands between two ages the nearer one is taken, and worked out as it is.
            let at = film.at().round() as usize;
            self.age = self.planet.as_ref().and_then(|p| (at < p.ages.len()).then_some(at));
            self.drawn = None;
            return;
        }
        if self.busy() { return; }
        let from = self.age.map_or(-1.0, |a| a as f32);
        self.begin_film(from);
    }
    fn begin_film(&mut self, from: f32) {
        let Some(planet) = self.planet.as_ref().filter(|p| !p.ages.is_empty()) else { return };
        let of = self.cast(planet);
        self.film = Some(AgesFilm::begin(planet, of, from));
    }
    fn cast(&self, planet: &Arc<Planet>) -> Cast { Cast { planet: Arc::as_ptr(planet) as usize, layer: self.layer, heights: self.heights, flat: self.flat } }

    /// True if a film is on, or being made.
    fn film_on(&mut self, seconds: f32) -> bool {
        // Another layer or other heights: the same past, and the film is made anew from where it stood.
        if let (Some(film), Some(planet)) = (&self.film, &self.planet) && film.of != self.cast(planet) { let at = film.at(); self.begin_film(at); }
        let Some(film) = &mut self.film else { return false };
        let next = film.go_on(seconds);
        self.age = Some(film.age());
        if let Some((ball, last)) = next {
            self.ball = Some(ball);
            self.drawn = None;
            if last { self.film = None; self.age = None; }
        }
        true
    }

    // ---------------------------------------------------------------- drawing

    fn draw_ball(&mut self) -> bool {
        let mut new = false;
        // A film has its own.
        if self.film.as_ref().is_some_and(|f| f.being_made().is_none()) { self.coming = None; return new; }
        if let Some((what, later)) = &self.coming {
            match later.come() {
                Come::NotYet => return false,
                Come::Here(ball) => {
                    self.drawn = Some(*what);
                    self.ball = Some(Arc::new(ball));
                    self.coming = None;
                    new = true;
                }
                Come::Never => self.coming = None,
            }
        }
        let (layer, heights, flat, month) = (self.layer, self.heights, self.flat, self.month as i32);
        if let Some(making) = &self.making {
            let glimpse = open(&making.watch.glimpse).clone();
            let Some(glimpse) = glimpse else { return new };
            let here = Arc::as_ptr(&glimpse) as usize;
            let what = Drawn { planet: here, age: None, layer, heights, flat, month };
            if self.glimpse_shown == here && self.drawn == Some(what) { return new; }
            self.glimpse_shown = here;
            let radius_km = self.settings.radius_km;
            self.coming = Some((what, Later::start(move || ball::ball_while_made(&glimpse, layer, heights, flat, radius_km))));
            return new;
        }
        let Some(planet) = self.planet.clone() else { return new };
        let age = self.age;
        let what = Drawn { planet: Arc::as_ptr(&planet) as usize, age, layer, heights, flat, month };
        if self.drawn != Some(what) {
            let month = self.month;
            self.coming = Some((what, Later::start(move || ball::ball(&planet, age, layer, heights, flat, month, None))));
        }
        new
    }

    // ---------------------------------------------------------------- the region

    pub fn clear_region(&mut self) {
        self.region = None;
        self.of_region = None;
        self.asked_region = None;
        self.region_coming = None;
        self.offer_coming = None;
    }
    pub fn set_region(&mut self, region: Region, came: Came, clock: f64) {
        if self.region.as_ref() != Some(&region) { self.region_moved = clock; }
        self.region = Some(region);
        self.came = came;
    }
    /// Another size: the best place for it, or round the place that the player has chosen.
    pub fn resize(&mut self, size: Size, facts: &Arc<Catalogue>) {
        self.size = size;
        match &self.region {
            Some(r) if self.came != Came::Offered => self.pick_region(r.middle),
            _ => self.offer(facts),
        }
    }
    /// Square kilometres of dry land in the region, once the land has been looked at where it lies now.
    pub fn land_km2(&self) -> Option<f64> {
        self.of_region.as_ref().filter(|_| !self.reckoning() && self.asked_region == self.region).map(|of| of.card.area_km2 * of.card.land_share)
    }
    /// The size that the region has by name, if it has one.
    pub fn sized(&self) -> Option<Size> { (self.region.is_none() || self.came != Came::Drawn).then_some(self.size) }
    /// The region of a game that is on its way: nothing else is offered in its place.
    pub fn hold_region(&mut self, region: Option<Region>) {
        self.offered = true;
        self.offer_coming = None;
        // Its card is not asked for: the computer has a region to make ready.
        self.asked_region = region.clone();
        // As it stands already, or that of a kept game, whose size nobody knows by name.
        if self.region != region { self.came = Came::Drawn; }
        self.region = region;
    }
    /// Back on the page of planets, the card is written after all.
    pub fn look_again(&mut self) { if self.of_region.is_none() { self.asked_region = None; } }
    pub fn offer(&mut self, facts: &Arc<Catalogue>) {
        let Some(planet) = self.planet.clone() else { return };
        let (facts, size) = (facts.clone(), self.size);
        self.turns = true;
        self.offer_coming = Some(Later::start(move || planet.offer(&facts, size)));
    }
    /// A region of the size that was chosen round a click, grown until it holds enough land.
    pub fn pick_region(&mut self, at: LatLon) {
        let Some(planet) = self.planet.clone() else { return };
        let size = self.size;
        self.turns = false;
        self.offer_coming = Some(Later::start(move || planet.region_at(at, size)));
    }

    /// The card is written while the region is held still, and not at every step of a drag.
    fn look_at_region(&mut self, facts: &Arc<Catalogue>, clock: f64) -> bool {
        let mut new = false;
        let Some(planet) = self.planet.clone().filter(|_| self.making.is_none()) else { return false };
        // The game offers one on each planet that is put on show.
        if !self.offered {
            self.offered = true;
            self.offer(facts);
        }
        if let Some(region) = take(&mut self.offer_coming)
            && self.hold.is_none()
        {
            if self.turns { self.to.at = region.middle; }
            self.set_region(region, if self.turns { Came::Offered } else { Came::Put }, clock);
            new = true;
        }
        if let Some(of) = take(&mut self.region_coming) {
            self.of_region = Some(of);
            new = true;
        }
        if let Some(region) = &self.region
            && self.asked_region.as_ref() != Some(region)
            && self.region_coming.is_none()
            && clock - self.region_moved > 0.25
        {
            let region = region.clone();
            self.asked_region = Some(region.clone());
            let facts = facts.clone();
            self.region_coming = Some(Later::start(move || {
                let card = planet.card(&region, &facts);
                let ores: Vec<OreId> = card.ores.iter().map(|o| o.0).collect();
                let never = matter::never_made(&facts, &ores, &card.crops);
                OfRegion { card, never }
            }));
            new = true;
        }
        new
    }

    /// Kilometres from west to east and from south to north.
    pub fn region_km(&self) -> Option<[f64; 2]> {
        let b = self.region.as_ref()?.outline.bounds();
        Some([f64::from(b.hi.x - b.lo.x) / geo::CM_IN_KM, f64::from(b.hi.y - b.lo.y) / geo::CM_IN_KM])
    }

    // ---------------------------------------------------------------- the eye

    pub fn move_on(&mut self, seconds: f32, down: &Down) -> bool {
        let r = self.radius_km();
        let step = (self.to.far_km / r * 28.0 * f64::from(seconds)).min(8.0);
        let (east, north) = (down.pull("west", "east"), down.pull("south", "north"));
        self.turn(east * step, north * step);
        let nearer = down.pull("nearer", "further");
        if nearer != 0.0 { self.zoom((nearer * f64::from(seconds) * 1.6).exp()); }
        let plays = self.film_on(seconds);
        self.ease(seconds) || plays
    }
    /// While a planet is made and behind the first page it turns by itself.
    pub fn drift(&mut self, seconds: f32) { self.turn(f64::from(seconds) * 2.0, 0.0); }

    pub fn turn(&mut self, east: f64, north: f64) {
        self.to.at.lon = around(self.to.at.lon + east);
        self.to.at.lat = (self.to.at.lat + north).clamp(-88.0, 88.0);
    }
    pub fn zoom(&mut self, times: f64) {
        let r = self.radius_km();
        self.to.far_km = (self.to.far_km * times).clamp(r * 0.12, r * 7.0);
    }
    fn ease(&mut self, seconds: f32) -> bool {
        let share = f64::from(1.0 - (-seconds * 8.0).exp());
        let lon = around(self.to.at.lon - self.eye.at.lon);
        let lat = self.to.at.lat - self.eye.at.lat;
        let near = (self.to.far_km / self.eye.far_km).ln();
        self.eye.flat = self.flat;
        self.to.flat = self.flat;
        self.eye.month = self.month;
        self.to.month = self.month;
        if lon.abs() + lat.abs() < 0.01 && near.abs() < 0.001 {
            self.eye.at = self.to.at;
            self.eye.far_km = self.to.far_km;
            return false;
        }
        self.eye.at.lon = around(self.eye.at.lon + lon * share);
        self.eye.at.lat += lat * share;
        self.eye.far_km *= (near * share).exp();
        true
    }

    /// The ground is held at one place of the window and let go at another.
    pub fn drag(&mut self, from: [f32; 2], to: [f32; 2], shape: f32) {
        let r = self.radius_km();
        // Degrees that the height of the window spans at the middle of the ball.
        let tall = (2.0 * self.eye.far_km * f64::from((FIELD / 2.0).tan()) / r).to_degrees().min(150.0);
        let (dx, dy) = (f64::from(to[0] - from[0]) * f64::from(shape), f64::from(to[1] - from[1]));
        let narrow = self.eye.at.lat.to_radians().cos().max(0.2);
        let east = if self.flat { 1.0 } else { narrow };
        self.turn(-dx * tall / east, dy * tall);
        self.eye.at = self.to.at;
    }

    pub fn pick(&self, screen: [f32; 2], shape: f32) -> Option<LatLon> { ball::pick(&self.eye, self.radius_km(), shape, screen) }

    /// Which part of the outline lies under a place, if any: its edges first.
    pub fn grip(&self, at: LatLon) -> Option<Hold> {
        let region = self.region.as_ref()?;
        let spot = region.to_spot(at.way(), self.radius_km())?;
        let b = region.outline.bounds();
        // An edge can be taken hold of within some points of it, from any height.
        let near = (self.eye.far_km * 1000.0 * geo::CM_IN_M * 0.012) as i64;
        let (x, y) = (i64::from(spot.x), i64::from(spot.y));
        let (w, e, s, n) = (i64::from(b.lo.x), i64::from(b.hi.x), i64::from(b.lo.y), i64::from(b.hi.y));
        if x < w - near || x > e + near || y < s - near || y > n + near { return None; }
        let side = |v: i64, lo: i64, hi: i64| if (v - lo).abs() <= near { -1 } else if (v - hi).abs() <= near { 1 } else { 0 };
        let (ex, ey) = (side(x, w, e), side(y, s, n));
        if ex != 0 || ey != 0 { return Some(Hold::Edge { x: ex, y: ey }); }
        let (kx, ky) = spot.km();
        Some(Hold::Region { from: [kx, ky] })
    }

    /// The region follows the pointer: moved, stretched, or drawn anew.
    pub fn pull(&mut self, at: LatLon, clock: f64) {
        let r = self.radius_km();
        let Some(hold) = self.hold else { return };
        let new = match hold {
            Hold::Ball => None,
            Hold::Corner { at: corner } => {
                let middle = halfway(corner, at);
                let flat = Region::rectangle(middle, 1.0, 1.0);
                let (Some(a), Some(b)) = (flat.to_spot(corner.way(), r), flat.to_spot(at.way(), r)) else { return };
                let (a, b) = (a.km(), b.km());
                Some(Region::rectangle(middle, (a.0 - b.0).abs().max(20.0), (a.1 - b.1).abs().max(20.0)))
            }
            Hold::Region { from } => {
                let (Some(region), Some(km)) = (&self.region, self.region_km()) else { return };
                let Some(spot) = region.to_spot(at.way(), r) else { return };
                let (x, y) = spot.km();
                let middle = region.to_way(Spot::from_m((x - from[0]) * 1000.0, (y - from[1]) * 1000.0), r).lat_lon();
                Some(Region::rectangle(middle, km[0], km[1]))
            }
            Hold::Edge { x: ex, y: ey } => {
                let (Some(region), Some(km)) = (&self.region, self.region_km()) else { return };
                let Some(spot) = region.to_spot(at.way(), r) else { return };
                let (x, y) = spot.km();
                // The side across from the one that is held stays where it is.
                let stretch = |side: i8, now: f64, half: f64| match side {
                    0 => (0.0, half * 2.0),
                    s => {
                        let s = f64::from(s);
                        let long = (now * s + half).max(20.0);
                        ((long - 2.0 * half) / 2.0 * s, long)
                    }
                };
                let ((mx, wide), (my, tall)) = (stretch(ex, x, km[0] / 2.0), stretch(ey, y, km[1] / 2.0));
                let middle = region.to_way(Spot::from_m(mx * 1000.0, my * 1000.0), r).lat_lon();
                Some(Region::rectangle(middle, wide, tall))
            }
        };
        if let Some(new) = new { self.set_region(new, match hold { Hold::Region { .. } if self.came != Came::Drawn => Came::Put, _ => Came::Drawn }, clock); }
    }
}

/// Degrees of longitude, brought back between -180 and 180.
fn around(lon: f64) -> f64 { (lon + 180.0).rem_euclid(360.0) - 180.0 }

fn halfway(a: LatLon, b: LatLon) -> LatLon { LatLon { lat: (a.lat + b.lat) / 2.0, lon: around(a.lon + around(b.lon - a.lon) / 2.0) } }

fn only_ground_differs(a: &Settings, b: &Settings) -> bool {
    a.seed == b.seed
        && planet::knobs().iter().all(|k| k.group == planet::Group::Ground || (k.get)(a) == (k.get)(b))
        && planet::knobs().iter().any(|k| k.group == planet::Group::Ground && (k.get)(a) != (k.get)(b))
}

/// Where a place on the ball or the flat map is seen, 0 to 1 from the top left. None if it
/// lies on the far side.
pub(crate) fn on_window(eye: &BallEye, radius_km: f64, shape: f32, at: LatLon) -> Option<[f32; 2]> {
    let stand = ball::stand(eye, radius_km);
    let r = radius_km;
    let p: [f64; 3] = if eye.flat {
        let km = r * std::f64::consts::PI / 180.0;
        [at.lon * km, 0.0, -at.lat * km]
    } else {
        let w = at.way().0;
        [f64::from(w[0]) * r, f64::from(w[2]) * r, -f64::from(w[1]) * r]
    };
    let to = |v: [f32; 3]| [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])];
    let less = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let one = |a: [f64; 3]| { let l = dot(a, a).sqrt().max(1e-9); [a[0] / l, a[1] / l, a[2] / l] };
    let from = to(stand.eye);
    // The far side of the ball is hidden by the ball.
    if !eye.flat && dot(less(from, p), p) <= 0.0 { return None; }
    let ahead = one(less(to(stand.to), from));
    let right = one(cross(ahead, to(stand.up)));
    let up = cross(right, ahead);
    let d = less(p, from);
    let deep = dot(d, ahead);
    if deep <= 0.0 { return None; }
    let half = f64::from((ball::LENS / 2.0).tan());
    let (x, y) = (dot(d, right) / deep / (half * f64::from(shape)), dot(d, up) / deep / half);
    Some([(x as f32 + 1.0) / 2.0, (1.0 - y as f32) / 2.0])
}

/// The outline of a region as it is seen, in pieces where part of it is hidden.
pub(crate) fn outline(region: &Region, eye: &BallEye, radius_km: f64, shape: f32) -> Vec<Vec<[f32; 2]>> {
    let ring = &region.outline.0;
    let mut out: Vec<Vec<[f32; 2]>> = vec![Vec::new()];
    let mut from_the_start = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        for step in 0..24 {
            let mut at = region.to_way(a.toward(b, f64::from(step) / 24.0), radius_km).lat_lon();
            // The flat map goes round and round: the nearest of the places where the region lies on it, and that in one piece.
            if eye.flat { at.lon = eye.at.lon + around(region.middle.lon - eye.at.lon) + around(at.lon - region.middle.lon); }
            let seen = on_window(eye, radius_km, shape, at);
            if i == 0 && step == 0 { from_the_start = seen.is_some(); }
            match seen {
                Some(p) => out.last_mut().expect("there is always one").push(p),
                None => if out.last().is_some_and(|l| !l.is_empty()) { out.push(Vec::new()); },
            }
        }
    }
    // It is a ring: where its first spot and its last are both seen, the last piece goes on into the first.
    if from_the_start && out.last().is_some_and(|l| !l.is_empty()) {
        if out.len() == 1 { let first = out[0][0]; out[0].push(first); } else if let Some(mut last) = out.pop() {
            last.append(&mut out[0]);
            out[0] = last;
        }
    }
    out.retain(|l| l.len() > 1);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The south-west corner, where the ring begins, was left open as soon as another part of the region lay behind the ball.
    #[test]
    fn the_first_corner_is_closed_though_a_part_is_hidden() {
        let region = Region::rectangle(LatLon { lat: 0.0, lon: 0.0 }, 300.0, 200.0);
        // Seen so far from the west that its eastern side lies behind the rim.
        let eye = BallEye { at: LatLon { lat: 0.0, lon: -70.0 }, far_km: 1000.0, flat: false, month: 0.0 };
        let first = on_window(&eye, 350.0, 1.5, region.to_way(region.outline.0[0], 350.0).lat_lon()).expect("it is in sight");
        let pieces = outline(&region, &eye, 350.0, 1.5);
        assert!(pieces.iter().all(|l| l.first() != l.last()), "none of it is hidden");
        assert!(pieces.iter().any(|l| l[1..l.len() - 1].contains(&first)), "the line stops at the first corner");
    }
}
