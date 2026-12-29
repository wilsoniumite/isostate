//! What a game begins from, out of the words of a command: the facts, a planet, a region on
//! it, a beginning. The same for every command that needs a world.

use super::args::{Args, numbers};
use super::names::{Plain, Telling, unknown};
use crate::carried;
use base::*;
use board::{Beginning, Start};
use facts::{Catalogue, Trouble};
use game::{Game, Shelf};
use matter::{Physics, Worked};
use planet::{LatLon, Planet, Region, Settings, Size};
use std::path::PathBuf;
use std::sync::Arc;
use ui::Words;

/// Stands at the end of the help of every command that takes these.
macro_rules! setup_help {
    () => {
        "
  What it begins from
    --world NAME        one of the worlds on which things are tried again and again, instead of all that
                        follows; `iso-run worlds` lists them
    --facts FOLDER      reads the facts there, and not those the program carries
    --shelf FOLDER      where planets are kept and looked for (default: saves/trials)
    --planet FILE       a kept planet
    --number N          the planet of this number (default 1). It is made if the shelf does
                        not hold it, which takes a minute, and kept for the next time
    --quick             a coarse planet, made in seconds
    --set NAME=VALUE    a setting of the planet, by its name; `iso-run look --settings`
                        lists them. Can be given several times
    --region LAT,LON[,WIDE_KM,TALL_KM]
                        its middle (default: the region the planet offers)
    --sized SIZE        of the region that is offered, or that is laid round LAT,LON: small (120 by 160 km),
                        usual (170 by 238, the default) or large (240 by 336)
    --cut WIDE_KM,TALL_KM
                        so much round the middle of the region that the planet offers. 120,160 has some five
                        towns and is quick. For the coarse planets 1 to 12 it is the ground on which things have
                        been tried since December 2026, wherever their offer lies now; 240,336 is their old usual region
    --start KIND        half (half settled, the default), settled or new
    --old LAT,LON       of a half settled region: the land on which this place lies is the old country, from
                        sea to sea, and every other land in the region is empty
    --full X            how full the old country is beside England in 1750 (default 1)
    --settlers          people may come by sea
    --luck N            another run of luck on the same ground (default 1)
    --from YEAR         opens in a later year than 1750, up to 2020: a guess at how a country of
                        that year stands, since nobody has lived the years before
    --before YEARS      lived unseen before the first day (default 0)
    --given KEY=VALUE   changes a given number. Can be given several times
    --game FOLDER       planet, region, facts and beginning of a game that was played (`iso-run opened`)
    --take-up FILE      goes on from a world that a run put away (`iso-run worth --keep-at`), with the
                        facts and the givens it had. Say the rest as it was said then. With --luck N above 1
                        one coin is moved on its first day, and from there on it is another history; --given
                        changes a number from that day on
    --facts-of-today    with --take-up: goes on by the facts of this program (or --facts), and not by those it was lived with
"
    };
}
pub(crate) use setup_help;

pub(crate) struct Setup {
    pub words: Words,
    pub facts: Arc<Catalogue>,
    pub planet: Arc<Planet>,
    pub region: Region,
    pub beginning: Beginning,
    pub givens: Givens,
    /// A world that was put away, to go on from.
    pub take_up: Option<PathBuf>,
    /// It goes on by the facts of today.
    pub anew: bool,
}

impl Setup {
    pub fn from(args: &mut Args) -> Result<Setup, String> {
        let words = carried::words("en")?;
        if let Some(folder) = args.text("game")? { return of_a_game(args, words, &PathBuf::from(folder)); }
        let facts = Arc::new(work_out(args)?.catalogue);
        let shelf = shelf(args)?;
        let planet = Arc::new(planet(args, &shelf, &facts, &words)?);
        let region = region(args, &planet, &facts)?;
        // The game would not let anybody begin there. Here it may be tried all the same, but
        // nobody should wonder at what comes of it.
        if let Some(why) = planet.card(&region, &facts).refused {
            eprintln!("on the screen this region is refused: {}", Plain { words: &words, facts: &facts, board: None }.say(&why));
        }
        let beginning = beginning(args, &planet, &region)?;
        let givens = givens(args)?;
        let take_up = args.text("take-up")?.map(PathBuf::from);
        let anew = args.flag("facts-of-today");
        Ok(Setup { words, facts, planet, region, beginning, givens, take_up, anew })
    }

    pub fn names(&self) -> Plain<'_> { Plain { words: &self.words, facts: &self.facts, board: None } }

    pub fn game(&self, name: &str) -> Game {
        let mut game = Game::new(name.to_string(), self.planet.clone(), self.region.clone(), self.facts.clone(), self.beginning.clone());
        game.givens = self.givens.clone();
        game
    }
}

/// The planet, the region and the facts of a game that was played.
fn of_a_game(args: &mut Args, words: Words, folder: &std::path::Path) -> Result<Setup, String> {
    let game = game::Opened::open(folder).map_err(|e| e.to_string())?.game;
    let take_up = args.text("take-up")?.map(PathBuf::from);
    let mut beginning = game.beginning.clone();
    let mut givens = givens(args)?;
    // From a state of it another luck is one coin in another purse; from its first day it is another number.
    match args.text("luck")? {
        Some(n) => beginning.seed = n.parse().map_err(|e| format!("--luck {n}: {e}"))?,
        None if take_up.is_some() => beginning.seed = 1,
        None => {}
    }
    if take_up.is_none() {
        let mut all = game.givens.clone();
        for (key, value) in givens.changed() { all.set(key, value); }
        givens = all;
    }
    Ok(Setup { words, facts: game.facts, planet: game.planet, region: game.region, beginning, givens, take_up, anew: false })
}

pub(crate) fn physics(args: &mut Args) -> Result<Physics, String> {
    match args.text("facts")? {
        None => matter::earth().map_err(all_of),
        Some(folder) => {
            let facts = facts::load(&PathBuf::from(&folder)).map_err(all_of)?;
            Ok(Physics { name: folder, from: Some("Earth".to_string()), facts })
        }
    }
}

pub(crate) fn work_out(args: &mut Args) -> Result<Worked, String> { matter::work_out(&physics(args)?, &matter::Here::default()).map_err(all_of) }

pub(crate) fn all_of(troubles: Vec<Trouble>) -> String { troubles.iter().map(|t| t.to_string()).collect::<Vec<_>>().join("\n") }

/// Trials have a shelf of their own, so that they never lie among somebody's games.
pub(crate) fn shelf(args: &mut Args) -> Result<Shelf, String> { Ok(Shelf { folder: args.text("shelf")?.map_or_else(|| PathBuf::from("saves/trials"), PathBuf::from) }) }

/// Reads it, finds it on the shelf, or makes it.
pub(crate) fn planet(args: &mut Args, shelf: &Shelf, facts: &Catalogue, words: &Words) -> Result<Planet, String> {
    if let Some(file) = args.text("planet")? { return shelf.planet(&PathBuf::from(file)).map_err(|e| e.to_string()); }
    let settings = settings(args)?;
    if let Some(there) = on_the_shelf(&settings, shelf)? { return Ok(there); }
    let planet = planet::make(&settings, &matter::Here::default(), facts, &Telling::new(Plain { words, facts, board: None }));
    keep_it(planet, shelf)
}

/// The name says all that it was made from, so the same words find the same planet.
fn name_of(settings: &Settings) -> String { format!("Trial {} {:08x}", settings.seed, keep::fingerprint(&keep::to_bytes(settings)) as u32) }

/// A planet of these settings that somebody made before.
pub(crate) fn on_the_shelf(settings: &Settings, shelf: &Shelf) -> Result<Option<Planet>, String> {
    let name = name_of(settings);
    let Some(there) = shelf.planets().into_iter().find(|p| p.name == name) else { return Ok(None) };
    eprintln!("the planet is on the shelf: {}", there.path.display());
    shelf.planet(&there.path).map(Some).map_err(|e| e.to_string())
}

/// The same planet, on the shelf from now on if it was not yet.
pub(crate) fn kept(planet: Planet, shelf: &Shelf) -> Result<Planet, String> { if planet.name == name_of(&planet.settings) { Ok(planet) } else { keep_it(planet, shelf) } }

pub(crate) fn keep_it(mut planet: Planet, shelf: &Shelf) -> Result<Planet, String> {
    planet.name = name_of(&planet.settings);
    let path = shelf.keep_planet(&planet).map_err(|e| e.to_string())?;
    eprintln!("the planet is made and kept: {}", path.display());
    Ok(planet)
}

/// Kilometres from point to point on a coarse planet.
pub(crate) const COARSE_KM: f64 = 2.8;

pub(crate) fn settings(args: &mut Args) -> Result<Settings, String> {
    let mut settings = Settings { seed: args.number("number", 1)?, ..Settings::default() };
    let mut turns = args.texts("set")?;
    if args.flag("quick") { turns.insert(0, format!("spacing_km={COARSE_KM}")); }
    for turn in turns {
        let (name, value) = turn.split_once('=').ok_or(format!("--set {turn}: write NAME=VALUE"))?;
        let knob = planet::knobs().iter().find(|k| k.name == name).ok_or_else(|| unknown("setting", name, planet::knobs().iter().map(|k| k.name.to_string())))?;
        let value: f64 = value.parse().map_err(|e| format!("--set {turn}: {e}"))?;
        if value < knob.lo || value > knob.hi { eprintln!("{name} goes from {} to {}; {value} is brought between them", knob.lo, knob.hi); }
        (knob.set)(&mut settings, value);
    }
    Ok(settings)
}

pub(crate) fn region(args: &mut Args, planet: &Planet, facts: &Catalogue) -> Result<Region, String> {
    let cut = args.numbers("cut")?;
    let asked = args.text("sized")?;
    let size = match asked.as_deref() {
        None | Some("usual") => Size::Usual,
        Some("small") => Size::Small,
        Some("large") => Size::Large,
        Some(other) => return Err(format!("--sized {other}: there is small, usual and large")),
    };
    if asked.is_some() && cut.is_some() { return Err("--cut says how large it is, and so does --sized".to_string()); }
    let region = match args.numbers("region")?.as_deref() {
        None => match cut.as_deref() {
            None => planet.offer(facts, size),
            Some([wide, tall]) => cut_from(planet, facts, *wide, *tall),
            Some(_) => return Err("--cut wants WIDE_KM,TALL_KM".to_string()),
        },
        Some(_) if cut.is_some() => return Err("--region says how large it is; --cut is for the region the planet offers".to_string()),
        Some([lat, lon]) => planet.region_at(LatLon { lat: *lat, lon: *lon }, size),
        Some([_, _, _, _]) if asked.is_some() => return Err("--region says how large it is, and so does --sized".to_string()),
        Some([lat, lon, wide, tall]) => Region::rectangle(LatLon { lat: *lat, lon: *lon }, *wide, *tall),
        Some(_) => return Err("--region wants LAT,LON or LAT,LON,WIDE_KM,TALL_KM".to_string()),
    };
    Ok(region)
}

/// So much ground round the place where a planet is tried, or round the middle of what it offers.
pub(crate) fn cut_from(planet: &Planet, facts: &Catalogue, wide_km: f64, tall_km: f64) -> Region {
    let middle = super::worlds::middle_of_trials(planet).unwrap_or_else(|| planet.offer(facts, Size::Usual).middle);
    Region::rectangle(middle, wide_km, tall_km)
}

/// For a command that looks at the ground alone: what a named world says of how a game begins there is of no use to it, and no fault.
pub(crate) fn leaves_the_beginning(args: &mut Args) -> Result<(), String> {
    for name in ["old", "start", "full", "luck", "from", "before"] { args.text(name)?; }
    args.texts("given")?;
    args.flag("settlers");
    Ok(())
}

fn beginning(args: &mut Args, planet: &Planet, region: &Region) -> Result<Beginning, String> {
    let usual = Beginning::default();
    let start = match args.text("start")?.as_deref() {
        None | Some("half") => Start::HalfSettled,
        Some("settled") => Start::Settled,
        Some("new") => Start::NewLand,
        Some(other) => return Err(format!("--start {other}: there is half, settled and new")),
    };
    let old_land = match args.numbers("old")?.as_deref() {
        None => None,
        Some(_) if start != Start::HalfSettled => return Err("--old says which land of a half settled region is the old one; it does not go with --start".to_string()),
        Some([lat, lon]) => Some(region.to_spot(LatLon { lat: *lat, lon: *lon }.way(), planet.settings.radius_km).filter(|s| region.outline.holds(*s)).ok_or(format!("--old {lat},{lon} lies outside the region"))?),
        Some(_) => return Err("--old wants LAT,LON".to_string()),
    };
    Ok(Beginning { start, old_land, full: args.number("full", usual.full)?, settlers: args.flag("settlers"), seed: args.number("luck", usual.seed)?, years_before: args.number("before", usual.years_before)?, year: args.number("from", usual.year)?.clamp(calendar::FIRST_YEAR, Beginning::LAST_YEAR) })
}

pub(crate) fn givens(args: &mut Args) -> Result<Givens, String> {
    let all = world::all_givens();
    let mut givens = Givens::default();
    for change in args.texts("given")? {
        let (key, value) = change.split_once('=').ok_or(format!("--given {change}: write KEY=VALUE"))?;
        // The last part of a key is enough where only one has it.
        let same: Vec<&&Given> = all.iter().filter(|g| g.key == key || g.key.rsplit("::").next() == Some(key)).collect();
        let given = match same.as_slice() {
            [one] => one,
            [] => return Err(unknown("given number", key, all.iter().map(|g| g.key.to_string()))),
            several => return Err(format!("several are called {key}: {}", several.iter().map(|g| g.key).collect::<Vec<_>>().join(", "))),
        };
        let value = numbers(value).filter(|v| v.len() == 1).ok_or(format!("--given {change}: no number"))?[0];
        givens.set(given.key, value);
    }
    Ok(givens)
}
