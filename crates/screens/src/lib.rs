//! The screens, from the start page to the last tooltip (design page 18).
//!
//! Knows: what the player has chosen (a place, a good, a year), which page is open, and
//! what each page shows.
//! Does not know: how any figure came about. It asks the record, or a part's card.
//! Promises: a fact is told in one place. Panel, map and graph turn to the same choice.
//! Labels on the screen, sentences in the tooltips.
//!
//! # Where to look
//!
//! | File | What it holds |
//! |---|---|
//! | `pages` | the order of a picture, and what every page may read; one file below it for each page |
//! | `act`, `doing` | everything a click can do, and the one place where it is done |
//! | `running` | the game at hand: the month on show, what is chosen, the maps over it |
//! | `globe` | the planet at hand, its making and the region on it |
//! | `camera`, `pointer`, `keys` | the eye, the mouse over the map, the keys |
//! | `tool` | an edit that is being put together, the brush, a way before it is built |
//! | `figures`, `held`, `naming`, `later` | lines from the record, tables that hold still, names, work on other threads |
//! | `through` | a way from town to town as one thing |
//! | `area` | a piece of country that was drawn on the map, as a place with its sums |
//! | `film` | the same walk round a town through all its years |
//! | `leaving` | arrows where the window cuts off a flow |
//! | `given` | names that the player gave to rivers, roads and hills |
//! | `twins` | what is the same in two histories, whatever number it has in each |
//! | `parts`, `inks` | the small pieces every page is laid out with |
//!
//! One more page is one more file under `pages/`, an entry in [`Side`] and a line in
//! `pages::frame`.

use base::*;
use board::Thing;
use draw::Painter;
use facts::Catalogue;
use game::{Player, Shelf};
use std::sync::Arc;
use ui::Doing;

pub mod act;
mod ages;
mod area;
mod camera;
mod doing;
mod figures;
mod film;
mod globe;
mod held;
mod inks;
mod kept;
mod keys;
mod gallery;
mod given;
mod later;
mod leaving;
mod naming;
pub mod pages;
mod pace;
mod parts;
mod pointer;
mod running;
mod through;
mod told;
mod tool;
mod twins;

pub use act::{Act, Pick, Side};

/// What is chosen at any time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice { pub place: Option<Thing>, pub good: Option<GoodId>, pub idea: Option<IdeaId>, pub day: Option<Day> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Page { Goods, Towns, People, Ideas, Money, Government, News, Edits, Rules }

/// The hour at which night is switched on: it is dark, and whoever has a lamp sits by it.
pub const EVENING: f32 = 21.5;

/// The speeds by the names they have in the settings and, after `speed.`, among the words.
pub(crate) const SPEEDS: [(&str, game::Speed); 6] =
    [("days", game::Speed::Days), ("slow", game::Speed::Slow), ("steady", game::Speed::Steady), ("quick", game::Speed::Quick), ("fast", game::Speed::Fast), ("as_fast", game::Speed::AsFastAsItGoes)];
pub(crate) fn speed_named(name: &str) -> game::Speed { SPEEDS.iter().find(|s| s.0 == name).map_or(game::Speed::Steady, |s| s.1) }
pub(crate) fn name_of_speed(speed: game::Speed) -> &'static str { SPEEDS.iter().find(|s| s.1 == speed).map_or("steady", |s| s.0) }

/// The sun over a place of the region, with the rain or the snow of that month, for pictures by command: on one day of a wet month it
/// rains, and on another it is fair.
pub fn sky(sight: &record::Sight, eye: &scene::Eye, when: scene::When) -> draw::Sun { pages::sky(sight, eye, when, f64::from(when.season) * 365.0 * 16.0) }

/// The planets that come with the game, by the key of their name in the words and with their
/// settings, for whoever packs a copy that has them made.
pub fn ready_planets() -> Vec<(String, planet::Settings)> { globe::READY.iter().map(|p| (format!("planet.ready.{}", p.key), p.settings())).collect() }

/// The cut through the land as the screens would lay it for this eye, for pictures by command.
/// `times` is how many times too deep it is drawn, nought for as many as fill the face.
pub fn cut(sight: &record::Sight, eye: &scene::Eye, times: f32, unknown_too: bool) -> scene::SliceFace {
    let ([from, to], deep, times) = running::cut_of(eye, times);
    scene::slice(sight, from, to, deep, times, unknown_too)
}

/// A language the pages can be read in: by what it stands in the settings, and its own name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tongue { pub key: String, pub name: String }

/// Where words come from. The program knows, because it carries some of them and finds others
/// in files beside the kept games; the folder is that of the shelf.
#[derive(Clone, Copy)]
pub struct Tongues {
    pub all: fn(&std::path::Path) -> Vec<Tongue>,
    pub words: fn(&str, &std::path::Path) -> Result<ui::Words, String>,
    /// Writes every phrase into a new file, to be put into another language, and says where.
    pub write: fn(&std::path::Path) -> Result<std::path::PathBuf, String>,
}

/// Everything the program does after its window is open.
pub struct Screens { pub(crate) inside: Box<pages::Inside> }

/// Settings of the program, not of a game.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub language: String,
    pub full_screen: bool,
    /// "plain", "usual" or "fine".
    pub quality: String,
    pub at_most: Option<u32>,
    pub hills: f32,
    pub text: f32,
    /// What the pages are laid on: "day" or "dark".
    pub papers: String,
    /// Inks that can be told apart without seeing red and green.
    pub apart: bool,
    /// Only what is looked at is sharp, which makes the land look like a photographed model.
    pub narrow_focus: bool,
    /// Whether snow and leaves come and go, and whether it grows dark, where the years pass slowly enough to see it.
    pub seasons: bool,
    pub days: bool,
    /// How fast a game runs when it is begun or opened: as it was last wanted. By the names of
    /// [`speed_named`].
    pub speed: String,
    /// By kind of sound, 0 to 1.
    pub loud: std::collections::BTreeMap<String, f32>,
    pub news: Vec<String>,
    pub keys: std::collections::BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: "en".to_string(),
            full_screen: false,
            quality: "usual".to_string(),
            at_most: Some(60),
            hills: scene::HILLS,
            text: 1.0,
            papers: "day".to_string(),
            apart: false,
            narrow_focus: false,
            seasons: true,
            days: true,
            speed: "steady".to_string(),
            loud: pages::settings::LOUD.iter().map(|k| (k.to_string(), 0.7)).collect(),
            news: pages::news::KINDS.iter().map(|k| k.to_string()).collect(),
            keys: keys::usual(),
        }
    }
}

impl Screens {
    pub fn new(shelf: Shelf, settings: Settings, words: ui::Words, tongues: Tongues) -> Screens {
        Screens { inside: Box::new(pages::Inside::new(shelf, settings, words, tongues)) }
    }
    pub fn hear(&mut self, doing: Doing) { self.inside.hear(doing); }
    /// Moves everything on by the seconds since the last picture and paints. Never waits
    /// for the world. True if another picture is wanted soon.
    pub fn picture(&mut self, painter: &mut Painter, seconds: f32) -> bool { self.inside.picture(painter, seconds) }
    /// What would be painted now, with its pages and names, as bytes of a png file. For
    /// pictures by command: call [`Screens::picture`] until [`Screens::ready`], and for a
    /// moment longer if a card is open, because a part may still be working it out.
    pub fn photograph(&mut self, painter: &mut Painter, wide: u32, high: u32) -> Vec<u8> { self.inside.photograph(painter, wide, high) }
    /// Moves everything on like [`Screens::picture`] and hands over what the window would show; when
    /// `bare`, without the pages and the names.
    pub fn film(&mut self, painter: &mut Painter, seconds: f32, bare: bool, wide: u32, high: u32) -> draw::OfAFilm { self.inside.film(painter, seconds, bare, wide, high) }
    /// Everything that can be made, as the game at hand has it, or as it is on Earth. None
    /// until it has been worked out.
    pub fn facts(&self) -> Option<Arc<Catalogue>> {
        let st = &self.inside.st;
        st.run.as_ref().and_then(|r| r.sight.as_ref()).map(|s| s.facts.clone()).or_else(|| st.facts().cloned())
    }
    pub fn settings(&self) -> &Settings { &self.inside.st.settings }
    pub fn heard(&self) -> scene::Heard { self.inside.st.heard() }
    /// What is to be heard of the panels since this was last asked: "click", "open", "close",
    /// "good_news", "bad_news".
    pub fn rings(&mut self) -> Vec<&'static str> { std::mem::take(&mut self.inside.st.rings) }
    pub fn wants_to_quit(&self) -> bool { self.inside.st.quit }
    /// For pictures by command: opens a game at a view, as a player would.
    pub fn open(&mut self, player: Player) { self.inside.st.play(player); }
    pub fn show(&mut self, eye: scene::Eye, views: Vec<views::Chosen>, page: Option<Page>, day: Option<Day>) { self.inside.st.show_at(eye, views, page, day); }
    /// Is everything there that [`Screens::show`] asked for? For pictures by command, which
    /// have time to wait.
    pub fn ready(&self) -> bool { self.inside.st.is_ready() }
    /// Is a film being taken, or a sheet of pictures?
    pub fn takes_pictures(&self) -> bool { self.inside.st.shots.film.is_some() || self.inside.st.shots.sheet.is_some() }
    /// What is still on its way when [`Screens::ready`] says no.
    pub fn waits_for(&self) -> String { self.inside.st.waits_for() }
    /// The region on show and how the game stands, if one is open.
    pub fn sight(&self) -> Option<Arc<record::Sight>> { self.inside.st.run.as_ref()?.sight.clone() }
    pub fn record(&self) -> Option<Arc<record::Record>> { self.inside.st.run.as_ref().map(|r| r.player.record()) }
    pub fn standing(&self) -> Option<game::Standing> { self.inside.st.run.as_ref().map(|r| r.player.standing()) }
    /// The place that is chosen.
    pub fn chosen(&self) -> Option<Thing> { self.inside.st.run.as_ref()?.choice.place }
    /// From where the land is seen just now.
    pub fn eye(&self) -> Option<scene::Eye> { self.inside.st.run.as_ref().map(|r| r.camera.now) }
    /// Puts the eye somewhere, at once.
    pub fn look(&mut self, eye: scene::Eye) { if let Some(run) = &mut self.inside.st.run { run.camera.set(eye); } }
    /// Lays these views over the land in place of all others.
    pub fn lay(&mut self, views: Vec<views::Chosen>) { if let Some(run) = &mut self.inside.st.run { run.views = views; } }
    /// Does something as if it had been clicked. For a walk by command.
    pub fn act(&mut self, act: Act) { self.inside.st.act(act); }
    /// The toolkit, to be asked what stands where on the screen.
    pub fn ui(&mut self) -> &mut ui::Ui { &mut self.inside.ui }
    /// All that is on the pages and in their tooltips, a line of JSON for each text.
    pub fn told(&self) -> String { self.inside.told() }
    /// The page on show, for a command that opens one by name: "start", "planets", "credits".
    pub fn go_to(&mut self, page: &str) {
        let act = match page {
            "start" => Act::ToStart,
            "planets" => Act::ToPlanets,
            "beginning" => Act::ToBeginning,
            "settings" => Act::ToSettings,
            "credits" => Act::ToCredits,
            "whats_new" => Act::ToWhatsNew,
            "games" => Act::ToKeptGames,
            _ => Act::Nothing,
        };
        self.inside.st.act(act);
    }
}
