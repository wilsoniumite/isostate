//! One file for each page stands below this one. This file holds what they all draw from:
//! where the player is, what is being typed, what is at hand; and the order of a picture:
//!
//! 1. take in what has become ready on other threads;
//! 2. move the view on;
//! 3. lay out the pages, which only read;
//! 4. do what was clicked, and give the map what the pages did not want;
//! 5. paint.

pub(crate) mod area;
pub(crate) mod beginning;
pub(crate) mod card_places;
pub(crate) mod card_street;
pub(crate) mod card_things;
pub(crate) mod card_way;
pub(crate) mod cards;
pub(crate) mod compare;
pub(crate) mod credits;
pub(crate) mod editing;
pub(crate) mod edits;
pub(crate) mod find;
pub(crate) mod frame;
pub(crate) mod games;
pub(crate) mod good_card;
pub(crate) mod goods;
pub(crate) mod government;
pub(crate) mod graphs;
pub(crate) mod ideas;
pub(crate) mod loading;
pub(crate) mod lookup;
pub(crate) mod of_matter;
pub(crate) mod maps;
pub(crate) mod money;
pub(crate) mod news;
pub(crate) mod notes;
pub(crate) mod people;
pub(crate) mod pictured;
pub(crate) mod planet;
pub(crate) mod planet_card;
pub(crate) mod questions;
pub(crate) mod rules;
pub(crate) mod settings;
mod sizes;
pub(crate) mod start;
pub(crate) mod story;
pub(crate) mod surprise;
pub(crate) mod timeline;
mod uptake;
pub(crate) mod tips;
pub(crate) mod towns;
pub(crate) mod whats_new;
pub(crate) mod works_list;

use crate::act::{Act, ElKey, Side};
use crate::figures::{self, Points};
use crate::globe::Globe;
use crate::held::{By, Orders};
use crate::kept::Kept;
use crate::keys::Down;
use crate::later::Later;
use crate::naming::Names;
use crate::parts::{E, column, fill, scroll};
use crate::pointer::{ENTERED, Mouse};
use crate::running::{Other, Running};
use crate::{Page, Settings, Tongue, Tongues};
use base::*;
use board::{Board, Thing};
use draw::{Frame, Painter, Rect, Shown, Sun};
use facts::Catalogue;
use game::{KeptGame, Pace, Player, Shelf};
use record::{At, Figure, Record, Sight};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use ui::icons::Icons;
use ui::{Doing, Place, Ui, Words};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Where { Start, Planets, Beginning, Loading, Game, Games, Settings, Credits, WhatsNew }

pub(crate) struct Inside { pub ui: Ui, pub st: State }

/// Something that has to be answered with yes or no before it is done.
pub(crate) struct Sure { pub act: Act, pub asks: Said }

/// The facts of the world, worked out once while the start page is read.
pub(crate) enum Physics { Coming(Later<Result<Arc<Catalogue>, String>>), Here(Arc<Catalogue>), Broken(String) }

pub(crate) struct State {
    pub words: Arc<Words>,
    pub tongues: Tongues,
    /// The languages there are to choose from, and the words of a new one on their way to the
    /// toolkit.
    pub spoken: Vec<Tongue>,
    pub new_words: Option<Words>,
    pub icons: Icons,
    pub ruler: ui::Ruler,
    pub settings: Settings,
    pub shelf: Shelf,
    pub kept: Kept,
    pub physics: Physics,

    /// The window, in points, and the seconds since the program began. `moves` stands still
    /// while a game is paused, and people and carts with it, for they are the economy. Rain falls, smoke
    /// rises and water glitters by the clock all the same.
    pub size: [f32; 2],
    pub clock: f64,
    pub moves: f32,
    /// When something last changed that has to be drawn.
    pub restless: f64,
    pub at: Where,

    pub mouse: Mouse,
    /// What was done since the last picture, and whether it was done over a page.
    pub waiting: Vec<(Doing, bool)>,
    pub down: Down,
    /// The pointer is over a page, and the map does not hear it.
    pub over: bool,
    /// The box that Enter closed: what was typed there is meant.
    pub entered: Option<&'static str>,
    /// The box that the player is to be put into with the next picture.
    pub focus: Option<ui::ElId>,
    pub quit: bool,
    /// What is to be heard of the panels since the program last asked, by the names that
    /// `sound` has for them.
    pub rings: Vec<&'static str>,
    /// A button of the mouse went down and has not clicked anything yet. A slider that is
    /// dragged clicks once.
    pub pressed: bool,
    pub sure: Option<Sure>,
    pub key_for: Option<String>,

    pub orders: Orders,
    pub sorts: BTreeMap<ElKey, By>,
    /// Small choices of the pages, and what is being typed into them.
    pub puts: BTreeMap<String, String>,
    pub typed: BTreeMap<String, String>,

    pub globe: Globe,
    /// The small pictures of planets, settings and games.
    pub gallery: crate::gallery::Gallery,
    pub begin: beginning::Choices,
    /// What a year takes on this computer.
    pub pace: Option<Pace>,
    pub pace_coming: Option<Later<Pace>>,
    pub behind: start::Behind,
    pub run: Option<Running>,
    pub games: Vec<KeptGame>,
    pub coming: Option<loading::Coming>,
    pub shots: Shots,
}

/// Pictures that wait for the painter.
#[derive(Default)]
pub(crate) struct Shots {
    /// Of what is in view, without the pages: where to put it.
    pub of_view: Vec<PathBuf>,
    /// The same with the pages over it, as it stands on the screen.
    pub with_pages: Vec<PathBuf>,
    /// The same view in several years, taken one after another.
    pub sheet: Option<maps::Sheets>,
    /// The same walk round a town, a picture for each year.
    pub film: Option<crate::film::Film>,
}

/// The things of the world as small pictures, painted from the same shapes that stand on the map.
struct Painted;
impl ui::icons::Pictures for Painted {
    fn find(&self, key: &str) -> Option<u32> { scene::pictures::find(key) }
    fn paint(&self, number: u32, dots: u32) -> Vec<u8> { scene::pictures::paint(number, dots) }
}

impl Inside {
    pub fn new(shelf: Shelf, settings: Settings, words: Words, tongues: Tongues) -> Inside {
        ui::icons::give(Box::new(Painted));
        let mut ui = Ui::new(words.clone());
        ui.scale(settings.text);
        choose_inks(&settings);
        let (icons, ruler) = (ui.icons().clone(), ui.ruler());
        let kept = Kept::fetch(&shelf.folder);
        let physics = Physics::Coming(Later::start(work_out_physics));
        let games = shelf.games();
        let behind = start::Behind::begin(&games);
        let globe = Globe::new(shelf.planets());
        let st = State {
            words: Arc::new(words),
            tongues,
            spoken: Vec::new(),
            new_words: None,
            icons,
            ruler,
            settings,
            shelf,
            kept,
            physics,
            size: [1280.0, 720.0],
            clock: 0.0,
            moves: 0.0,
            restless: 0.0,
            at: Where::Start,
            mouse: Mouse::default(),
            waiting: Vec::new(),
            down: Down::default(),
            over: false,
            entered: None,
            focus: None,
            quit: false,
            rings: Vec::new(),
            pressed: false,
            sure: None,
            key_for: None,
            orders: Orders::default(),
            sorts: BTreeMap::new(),
            puts: BTreeMap::new(),
            typed: BTreeMap::new(),
            globe,
            gallery: Default::default(),
            begin: beginning::Choices::default(),
            pace: None,
            pace_coming: None,
            behind,
            run: None,
            games,
            coming: None,
            shots: Shots::default(),
        };
        Inside { ui, st }
    }

    pub fn hear(&mut self, doing: Doing) {
        // While somebody types, a letter is a letter and not a key of the game.
        let taken = self.st.key_for.is_none() && self.ui.takes(&doing);
        let typed_in = ENTERED.into_iter().find(|name| self.ui.typing_in(crate::parts::id(name)));
        self.ui.hear(&doing);
        match &doing {
            Doing::Press(_) => self.st.pressed = true,
            Doing::Resized(size) => self.st.size = [size[0].max(1.0), size[1].max(1.0)],
            Doing::Key { key: ui::KeyName::Enter, down: true, .. } if taken => { self.st.entered = self.st.entered.or(typed_in); return; }
            Doing::Key { down: true, .. } | Doing::Typed(_) if taken => return,
            _ => {}
        }
        let over = self.ui.over();
        self.st.waiting.push((doing, over));
    }

    pub fn picture(&mut self, painter: &mut Painter, seconds: f32) -> bool {
        // The painter knows the screen the window is on, also after it was moved to another.
        let (sheet, mut again) = self.go_on(painter.dots(), seconds);
        let st = &mut self.st;
        painter.paint(&st.drawn(&sheet));
        st.look_at_the_card(painter);
        again |= st.take_pictures(painter, &sheet);
        if again { st.restless = st.clock; }
        // After any change a card may still be asked for and shapes be on their way to the
        // graphics card, so a moment more is drawn. Then a paused region in which there is neither
        // water nor smoke nor rain is left in peace.
        let since = st.clock - st.restless;
        again || (st.at == Where::Game && painter.blows()) || st.lives() || st.waits() || since < 1.5 || (since < 4.0 && painter.wants_more())
    }

    /// What would be painted now, as bytes of a png file of this size, with a dot for each
    /// point.
    pub fn photograph(&mut self, painter: &mut Painter, wide: u32, high: u32) -> Vec<u8> {
        self.hear(Doing::Resized([wide as f32, high as f32]));
        let (sheet, _) = self.go_on(1.0, 0.0);
        painter.picture(&self.st.drawn(&sheet), wide, high)
    }

    /// The next picture as the window would show it, for a film; or the land alone.
    pub fn film(&mut self, painter: &mut Painter, seconds: f32, bare: bool, wide: u32, high: u32) -> draw::OfAFilm {
        let (mut sheet, _) = self.go_on(1.0, seconds);
        if bare { sheet.shapes.clear(); }
        let picture = painter.film(&self.st.drawn(&sheet), wide, high);
        self.st.look_at_the_card(painter);
        picture
    }

    /// All that the pages say just now, with what their tooltips would.
    pub fn told(&self) -> String {
        let places = self.st.places();
        crate::told::told(&self.st, &places.iter().map(|p| &p.el).collect::<Vec<_>>())
    }

    /// All of a picture but the painting. Gives what lies over the land, and whether anything
    /// has changed.
    fn go_on(&mut self, dots: f32, seconds: f32) -> (draw::Sheet, bool) {
        // After a sleep nothing should leap.
        let seconds = seconds.clamp(0.0, 0.2);
        let Inside { ui, st } = self;
        ui.dots(dots);
        st.clock += f64::from(seconds);
        if st.lives() { st.moves += seconds; }
        let mut again = st.take_in();
        st.draw_on();
        again |= st.gallery.take_in(ui);
        again |= st.move_on(seconds);

        let places = st.places();
        let (mut sheet, out) = {
            let st = &*st;
            ui.show(places, seconds, &mut |tip| tips::tell(st, tip))
        };
        st.over = out.over || st.sure.is_some();
        again |= out.again || !out.acts.is_empty();
        let clicked = !out.acts.is_empty() && std::mem::take(&mut st.pressed);
        let shown = st.shown();
        let acted = !out.acts.is_empty();
        for act in out.acts { st.act(act); }
        again |= st.hear_all();
        // What was just chosen or switched on is on the land in this very picture.
        if acted && st.at == Where::Game && let Some(run) = &mut st.run {
            run.lay(st.clock, st.size[1]);
            let chosen = chosen_on_map(run);
            run.mark(chosen);
        }
        st.ring(shown, clicked);
        ui.scale(st.settings.text);
        choose_inks(&st.settings);
        if let Some(words) = st.new_words.take() { ui.speak(words); }
        if let Some(id) = st.focus.take() { ui.focus(id); }

        st.draw_over(&mut sheet);
        (sheet, again)
    }
}

/// The papers and inks of the pages, and the inks of the graphs that lie on them.
fn choose_inks(settings: &Settings) {
    let dark = settings.papers == "dark";
    ui::Look::choose(dark, settings.apart);
    views::colour::choose(dark, settings.apart);
}

/// Read out of the games that were kept, away from the thread that draws.
pub(crate) fn pace_of(games: &[KeptGame]) -> Later<Pace> {
    let games = games.to_vec();
    Later::start(move || Pace::of(&games))
}

/// Earth's own physics, with everything that can be made by it.
fn work_out_physics() -> Result<Arc<Catalogue>, String> { facts_for(&facts::Here::default()) }

pub(crate) fn facts_for(here: &facts::Here) -> Result<Arc<Catalogue>, String> {
    let say = |t: Vec<facts::Trouble>| t.iter().map(|t| t.to_string()).collect::<Vec<_>>().join("\n");
    let earth = matter::earth().map_err(say)?;
    let worked = matter::work_out(&earth, here).map_err(say)?;
    Ok(Arc::new(worked.catalogue))
}

impl State {
    /// What the panel shows.
    fn shown(&self) -> Option<crate::act::Side> { self.run.as_ref().and_then(|r| r.side) }

    /// A card that comes or goes is heard, and otherwise the click that did something.
    fn ring(&mut self, before: Option<crate::act::Side>, clicked: bool) {
        let now = self.shown();
        if now != before { self.rings.push(if now.is_some() { "open" } else { "close" }); } else if clicked { self.rings.push("click"); }
        if let Some(run) = &mut self.run { self.rings.append(&mut run.rings); }
    }

    /// Is anything on the move that has to be drawn again and again?
    fn lives(&self) -> bool {
        match self.at {
            Where::Game => self.run.as_ref().is_some_and(|r| r.playing() || r.over_and_over.is_some() || r.camera.follow.is_some()),
            Where::Loading => true,
            Where::Start => self.behind.run.is_some() || self.globe.making.is_some(),
            Where::Planets | Where::Beginning => self.globe.making.is_some() || self.globe.film.is_some(),
            _ => false,
        }
    }

    /// On one of the pages behind which something is seen, with no game open.
    fn is_before_a_game(&self) -> bool { self.run.is_none() && matches!(self.at, Where::Start | Where::Games | Where::Settings | Where::Credits | Where::WhatsNew) }

    /// Is something being worked out on another thread that will have to be taken in?
    fn waits(&self) -> bool {
        matches!(self.physics, Physics::Coming(_))
            || self.pace_coming.is_some()
            || self.globe.waits()
            || self.gallery.waits()
            || self.behind.waits()
            || self.coming.is_some()
            || self.shots.sheet.is_some()
            || self.shots.film.is_some()
            || self.run.as_ref().is_some_and(|r| r.waits())
    }

    pub fn facts(&self) -> Option<&Arc<Catalogue>> { if let Physics::Here(f) = &self.physics { Some(f) } else { None } }

    /// Names outside a game.
    pub fn names(&self) -> Names<'_> { Names { words: &self.words, facts: self.facts().map(|f| &**f), sight: None, given: None } }
    pub fn w(&self, key: &str) -> String { self.words.get(key).to_string() }
    pub fn say(&self, said: &Said) -> String { self.words.say(said, &self.names()) }

    pub fn put(&self, key: &str) -> &str { self.puts.get(key).map_or("", String::as_str) }
    pub fn typed(&self, key: &str) -> &str { self.typed.get(key).map_or("", String::as_str) }

    fn take_in(&mut self) -> bool {
        let mut new = false;
        if let Physics::Coming(later) = &self.physics {
            match later.come() {
                crate::later::Come::NotYet => {}
                crate::later::Come::Here(Ok(facts)) => { self.physics = Physics::Here(facts); new = true; }
                crate::later::Come::Here(Err(why)) => { self.physics = Physics::Broken(why); new = true; }
                crate::later::Come::Never => { self.physics = Physics::Broken(String::new()); new = true; }
            }
        }
        if let Some(pace) = crate::later::take(&mut self.pace_coming) { self.pace = Some(pace); new = true; }
        let facts = self.facts().cloned();
        if facts.is_some() && let Some(n) = self.globe.wanted.take() { self.act(Act::Ready(n)); new = true; }
        new |= self.globe.take_in(facts.as_ref(), self.clock);
        if facts.is_some() && self.globe.is_free() && let Some(trial) = self.globe.next.take() { self.make_planet(trial); }
        // One that comes with the game goes on the shelf as soon as it is there, whole and as it
        // was asked for: next time it opens in a moment.
        if !self.globe.busy() && let Some(name) = self.globe.keep_as.clone() {
            // Somebody may have stopped it and asked for another meanwhile: only the planet that
            // was chosen for this name gets it.
            let whole = self.globe.planet.as_ref().is_some_and(|p| {
                let is_it = |r: &crate::globe::Ready| self.words.get(&format!("planet.ready.{}", r.key)) == name && r.settings() == p.settings;
                p.ages.len() >= p.settings.ages as usize && crate::globe::READY.iter().any(is_it)
            });
            if whole { self.globe.keep_as = None; self.globe.keep(name, &self.shelf); }
        }
        if self.globe.kept.is_empty() && self.globe.path.is_some() { self.globe.kept = self.shelf.planets(); }
        self.surprise_goes_on();
        new |= self.take_in_behind();
        new |= self.take_in_coming();
        let (clock, settings) = (self.clock, &self.settings);
        if let Some(run) = &mut self.run { new |= run.refresh(clock, settings); }
        new
    }

    fn move_on(&mut self, seconds: f32) -> bool {
        let shape = self.size[0] / self.size[1];
        match self.at {
            Where::Start | Where::Credits | Where::WhatsNew | Where::Games | Where::Settings if self.run.is_none() || self.at == Where::Start => self.move_behind(seconds, shape),
            Where::Planets | Where::Beginning => self.globe.move_on(seconds, &self.down),
            Where::Loading => self.move_coming(seconds),
            _ => self.move_game(seconds, shape),
        }
    }

    fn move_game(&mut self, seconds: f32, shape: f32) -> bool {
        let Some(run) = &mut self.run else { return false };
        let (down, clock, moves, high) = (&self.down, self.clock, self.moves, self.size[1]);
        run.camera.shape(shape);
        run.camera.push(down.pull("west", "east"), down.pull("south", "north"), seconds);
        run.camera.turn(down.pull("turn_left", "turn_right") as f32, down.pull("tip_down", "tip_up") as f32, seconds);
        let nearer = down.pull("nearer", "further");
        if nearer != 0.0 { run.camera.zoom((nearer * f64::from(seconds) * 1.6).exp(), None); }
        run.stage.hills(self.settings.hills);
        let mut again = run.step(seconds, moves);
        again |= run.tell_the_time(seconds, [self.settings.seasons, self.settings.days]);
        if let Some(sight) = run.sight.clone() {
            run.stage.heads_for(&run.camera.to);
            again |= run.stage.look(&sight, &run.camera.now, run.when());
            again |= run.stage.waiting() > 0 || run.stage.holds_back();
        }
        run.lay(clock, high);
        let chosen = chosen_on_map(run);
        run.mark(chosen);
        run.cut_on();
        if let Some(preview) = &mut run.preview
            && let Some(plan) = crate::later::take(&mut preview.coming)
        {
            preview.plan = Some(plan);
            again = true;
        }
        // The region's story opens by itself when 2050 is over.
        if !run.ended && run.surprise.is_none() && run.standing.day >= last_day() && run.standing.looking_at.is_none() {
            run.ended = true;
            if run.playing() { run.order(game::Order::Pause); }
            run.show(Some(Side::Chronicle));
        }
        run.slides.retain(|s| clock - s.since < 14.0);
        again || !run.slides.is_empty()
    }

    fn places(&self) -> Vec<Place<Act>> {
        let mut places = match self.at {
            Where::Start => start::places(self),
            Where::Planets => planet::places(self),
            Where::Beginning => beginning::places(self),
            Where::Loading => loading::places(self),
            Where::Games => games::places(self),
            Where::Settings => settings::places(self),
            Where::Credits => credits::places(self),
            Where::WhatsNew => whats_new::places(self),
            Where::Game => frame::places(self),
        };
        if let Some(sure) = &self.sure { places.push(frame::ask(self, sure)); }
        places
    }

    /// The land, the planet or nothing, with the pages over it.
    fn drawn<'a>(&'a self, sheet: &'a draw::Sheet) -> Frame<'a> {
        let (seconds, air) = (self.moves, self.clock as f32);
        let hills = self.settings.hills;
        let run = match self.at {
            Where::Game => self.run.as_ref(),
            Where::Planets | Where::Beginning | Where::Loading => None,
            _ => self.behind.run.as_ref().or(self.run.as_ref()),
        };
        if let Some(run) = run
            && run.ready()
        {
            let chosen = if self.at == Where::Game { chosen_on_map(run) } else { None };
            return Frame { what: region(run, hills, chosen, true, f64::from(air)), seconds, air, sheet };
        }
        // The land that is gone down to is laid meanwhile.
        let next = self.coming.as_ref().filter(|_| self.at == Where::Loading).and_then(|c| c.land()).map(|run| (&run.stage, run.camera.now, hills));
        let what = self.globe.shown().map_or(Shown::Nothing, |(ball, eye)| Shown::Planet { ball, eye, next });
        Frame { what, seconds, air, sheet }
    }

    fn take_pictures(&mut self, painter: &mut Painter, pages: &draw::Sheet) -> bool {
        // A planet that has just been kept, as the page shows it.
        if let Some(path) = self.globe.path.clone().filter(|_| self.globe.wants_picture && !self.globe.busy()) {
            let picture = self.shelf.picture_of(&path);
            if let Some((ball, eye)) = self.globe.shown() {
                let empty = draw::Sheet { scale: 1.0, ..Default::default() };
                let eye = scene::ball::BallEye { far_km: self.globe.radius_km() * 2.35, flat: false, ..eye };
                let png = painter.picture(&Frame { what: Shown::Planet { ball, eye, next: None }, seconds: 0.0, air: 0.0, sheet: &empty }, 480, 400);
                write(&picture, &png);
                self.globe.wants_picture = false;
                self.globe.kept = self.shelf.planets();
            }
        }
        let Some(run) = &mut self.run else { self.shots = Shots::default(); return false };
        if !run.ready() { return false; }
        let empty = draw::Sheet { scale: 1.0, ..Default::default() };
        let (hills, seconds, air) = (self.settings.hills, self.moves, self.clock as f32);
        // How it looks now, for the list of kept games: soon after it was opened, and then every
        // two minutes while somebody is at it.
        const AGAIN_S: f64 = 120.0;
        if self.at == Where::Game {
            let last = *run.pictured.get_or_insert(self.clock - AGAIN_S + 6.0);
            if self.clock - last > AGAIN_S {
                run.pictured = Some(self.clock);
                let png = painter.picture(&Frame { what: region(run, hills, None, false, f64::from(air)), seconds, air, sheet: &empty }, 480, 300);
                write(&run.player.picture_path(), &png);
            }
        }
        for path in std::mem::take(&mut self.shots.of_view) {
            let png = painter.picture(&Frame { what: region(run, hills, None, false, f64::from(air)), seconds, air, sheet: &empty }, 1280, 720);
            write(&path, &png);
        }
        for path in std::mem::take(&mut self.shots.with_pages) {
            // The pages were laid out in the dots of this screen, so the picture has as many.
            let dots = self.size.map(|s| (s * pages.scale).round() as u32);
            let png = painter.picture(&Frame { what: region(run, hills, None, true, f64::from(air)), seconds, air, sheet: pages }, dots[0], dots[1]);
            write(&path, &png);
        }
        let film = crate::film::next(&mut self.shots.film, run, &self.words, &mut |run, wide, high| {
            painter.picture(&Frame { what: region(run, hills, None, false, f64::from(air)), seconds, air, sheet: &empty }, wide, high)
        });
        film || maps::next_of_sheet(&mut self.shots.sheet, run, &self.words, &mut |run, wide, high| {
            painter.picture(&Frame { what: region(run, hills, None, false, f64::from(air)), seconds, air, sheet: &empty }, wide, high)
        })
    }

    pub fn game_ctx(&self) -> Option<Ctx<'_>> { Ctx::of(self, self.run.as_ref()?) }

    /// A game goes on from the page that chose it.
    pub fn play(&mut self, player: Player) {
        let shape = self.size[0] / self.size[1];
        self.run = Some(Running::new(player, new_stage(), shape, crate::speed_named(&self.settings.speed)));
        self.at = Where::Game;
        self.behind.run = None;
        self.orders.forget_all();
    }
}

/// The stage with the pieces that the game has at present.
pub(crate) fn new_stage() -> scene::Stage { scene::Stage::usual() }

/// Fifty years after 2000 the usual run is over. The game goes on if one likes.
pub(crate) fn last_day() -> Day { Day::of(2051, Month(0), 1) }

fn write(path: &std::path::Path, bytes: &[u8]) {
    if let Some(folder) = path.parent() { let _ = std::fs::create_dir_all(folder); }
    let _ = std::fs::write(path, bytes);
}

/// Only what stands somewhere is marked on the map.
fn chosen_on_map(run: &Running) -> Option<Thing> {
    match run.side {
        Some(Side::Thing(t)) if run.place_of(t).is_some() => Some(t),
        _ => run.choice.place,
    }
}

/// The sun over the place looked at, and the rain or snow of the month there, gliding from
/// one month to the next. Beyond the coast and the edge of the region the sky is fair.
///
/// It is the sky of the land round about and not that of one tract. That of the next may be another, and then the light of
/// the whole picture leaped as the eye went over the line between them.
/// `seconds` by the clock on the wall: it rains for a while, and then it is fair.
pub(crate) fn sky(sight: &Sight, eye: &scene::Eye, when: scene::When, seconds: f64) -> Sun {
    let land = &sight.land;
    let sun = Sun::over(land.region.middle.lat + eye.at[1] / 1000.0 / (land.radius_km * std::f64::consts::PI / 180.0), when.season, when.hour);
    // The figure of a month is that of its middle.
    let along = (when.season * 12.0 - 0.5).rem_euclid(12.0);
    let (month, share) = (along as usize % 12, along.fract());
    let on = |of: &[f32; 12]| of[month] * (1.0 - share) + of[(month + 1) % 12] * share;
    let falls = |at: [f64; 2]| land.tract_at(Spot::from_m(at[0], at[1])).and_then(|t| land.tracts.get(t)).map_or([0.0, 10.0], |t| [on(&t.rain_mm), on(&t.warmth_c)]);
    // The mean of spots that lie in rows on the land and do not move along with the eye: each counts for nothing when it
    // comes within reach, and for the more the nearer it is.
    let within = |reach: f64| {
        const ROWS: i32 = 3;
        let apart = reach / f64::from(ROWS);
        let (mut sum, mut all) = ([0.0f32; 2], 0.0);
        for (i, j) in (-ROWS..=ROWS + 1).flat_map(|j| (-ROWS..=ROWS + 1).map(move |i| (i, j))) {
            let at = [((eye.at[0] / apart).floor() + f64::from(i)) * apart, ((eye.at[1] / apart).floor() + f64::from(j)) * apart];
            let much = 1.0 - ((at[0] - eye.at[0]).powi(2) + (at[1] - eye.at[1]).powi(2)) / (reach * reach);
            if much <= 0.0 { continue; }
            let (much, own) = ((much * much) as f32, falls(at));
            sum = [sum[0] + own[0] * much, sum[1] + own[1] * much];
            all += much;
        }
        sum.map(|s| s / all)
    };
    // As far round as one sees. The reach doubles by steps, and between two of them it is some of each.
    const NEAR_M: f64 = 2000.0;
    const WIDE_M: f64 = 16_000.0;
    let steps = ((eye.far * 0.5).clamp(NEAR_M, WIDE_M) / NEAR_M).log2();
    let [a, b] = [steps.floor(), steps.ceil()].map(|s| within(NEAR_M * s.exp2()));
    let [rain_mm, warmth_c] = [0, 1].map(|k| a[k] + (b[k] - a[k]) * steps.fract() as f32);
    sun.weather(rain_mm, warmth_c, seconds)
}

fn region(run: &Running, hills: f32, chosen: Option<Thing>, cut: bool, clock: f64) -> Shown<'_> {
    let eye = run.camera.now;
    let when = run.light();
    Shown::Region {
        stage: &run.stage,
        eye,
        when,
        sun: run.sight.as_ref().map_or_else(|| Sun::over(run.game.region.middle.lat, when.season, when.hour), |s| sky(s, &eye, when, clock)),
        hills,
        layers: run.over_the_land(chosen.is_some()),
        // Names are laid by `ui`, over the picture, where they can be clicked.
        labels: &[],
        slice: if cut { run.cut.as_ref().and_then(|c| c.face.as_ref()) } else { None },
        chosen,
    }
}

// ---------------------------------------------------------------- what a page of the game reads

/// Everything a page of the game may look at. It changes nothing.
#[derive(Clone, Copy)]
pub(crate) struct Ctx<'a> {
    pub st: &'a State,
    pub run: &'a Running,
    pub sight: &'a Sight,
    pub record: &'a Record,
    /// The number of this reading: what was worked out of it holds until the next.
    pub number: u64,
    pub names: Names<'a>,
}

impl<'a> Ctx<'a> {
    pub fn of(st: &'a State, run: &'a Running) -> Option<Ctx<'a>> {
        let read = run.read.as_ref()?;
        let sight: &'a Sight = &read.sight;
        Some(Ctx { st, run, sight, record: &read.record, number: read.number, names: Names { words: &st.words, facts: Some(&sight.facts), sight: Some(sight), given: Some(&read.given) } })
    }
    pub fn board(&self) -> &'a Board { &self.sight.board }
    pub fn facts(&self) -> &'a Catalogue { &self.sight.facts }
    pub fn day(&self) -> Day { self.sight.day }
    /// What the figures of an earlier day are told from. None in the present.
    pub fn earlier(&self) -> Option<game::Earlier> { self.run.standing.earlier }
    /// What was written down up to the day on show, and nothing of what came after it. Lines go on
    /// beyond that day, for one looks back to see what came of it; the paper, a story and the past
    /// on a card do not, for on that day nobody knew.
    pub fn so_far(&self) -> Arc<Record> {
        if self.run.standing.looking_at.is_none() { return self.run.read.as_ref().map(|r| r.record.clone()).unwrap_or_default(); }
        let end = Day::of_month_count(self.day().month_count() + 1) - 1;
        self.run.worked.so_far.get(self.number, 0, || self.record.until(end)).clone()
    }
    /// The region today, whichever day is on show: it knows where everything stands that ever stood.
    pub fn present(&self) -> Arc<Sight> { self.run.player.present().unwrap_or_else(|| Arc::new(self.sight.clone())) }
    /// A figure on the day on show.
    pub fn value(&self, figure: Figure) -> Option<f64> {
        let history = self.run.read.as_ref().map_or(0, |r| r.history.0);
        self.run.lines.value(history, self.record, figure, self.day()).map(f64::from)
    }
    pub fn other(&self) -> Option<&'a Other> { self.run.read.as_ref().and_then(|r| r.other.as_ref()) }

    pub fn w(&self, key: &str) -> String { self.st.words.get(key).to_string() }
    pub fn say(&self, said: &Said) -> String { self.st.words.say(said, &self.names) }
    pub fn num(&self, n: impl Counted, unit: Unit) -> String { self.st.words.alone(n, unit) }
    pub fn thing(&self, thing: Thing) -> String { self.names.thing(thing) }
    pub fn arg(&self, arg: Arg) -> String { self.say(&Said::new("a.name").with(arg)) }
    pub fn icon(&self, key: &str) -> ui::Icon { self.st.icons.find(key) }
    /// "April 1750".
    pub fn month(&self, day: Day) -> String {
        let d = day.date();
        self.say(&Said::new("date.month").with(Arg::Year(d.year)).with(Arg::Phrase(Word::from(format!("month.{}", frame::MONTHS[d.month.0 as usize % 12])))))
    }

    /// The town that is chosen, or that the chosen place belongs to. None in a year in which
    /// there was no such town yet.
    pub fn town(&self) -> Option<TownId> {
        let b = self.board();
        let at = |s: Spot| crate::naming::nearest_town(self.sight, s);
        match self.run.choice.place? {
            Thing::Town(t) => b.towns.get(t).map(|_| t),
            Thing::Works(w) => b.works.get(w).map(|w| w.town),
            Thing::Firm(f) => b.firms.get(f).map(|f| f.home),
            Thing::Group(g) => b.groups.get(g).map(|g| g.town),
            Thing::Bank(x) => b.banks.get(x).map(|x| x.town),
            Thing::Project(p) => b.projects.get(p).map(|p| p.town),
            Thing::Street(s) => self.sight.land.streets.get(s).map(|s| s.town),
            Thing::Site(s) => self.sight.land.sites.get(s).and_then(|s| s.town.or_else(|| at(s.gate))),
            Thing::Tract(t) => b.tracts.get(t).and_then(|t| t.market),
            _ => None,
        }
    }

    pub fn line(&self, figure: Figure) -> Arc<Points> {
        let history = self.run.read.as_ref().map_or(0, |r| r.history.0);
        self.run.lines.line(history, self.record, figure, self.st.clock)
    }
    /// The line of a figure as a graph has it: so many years, or all.
    pub fn drawn(&self, figure: Figure, years: Option<i32>) -> Arc<Points> {
        let history = self.run.read.as_ref().map_or(0, |r| r.history.0);
        self.run.lines.drawn(history, self.record, figure, years, self.st.clock)
    }
    /// A figure by whole years.
    pub fn yearly(&self, figure: Figure) -> Arc<figures::Years> {
        let history = self.run.read.as_ref().map_or(0, |r| r.history.0);
        self.run.lines.yearly(history, self.record, figure, self.st.clock)
    }
    pub fn drawn_beside(&self, figure: Figure, years: Option<i32>) -> Option<Arc<Points>> {
        let (o, figure) = (self.other()?, self.twin(figure)?);
        Some(self.run.lines.drawn(o.id.0, &o.record, figure, years, self.st.clock))
    }
    /// The same figure in the history beside this one. Nothing where that one has no such
    /// town, works or field.
    pub fn line_beside(&self, figure: Figure) -> Option<Arc<Points>> {
        let (o, figure) = (self.other()?, self.twin(figure)?);
        Some(self.run.lines.line(o.id.0, &o.record, figure, self.st.clock))
    }
    /// A figure of this history as the other one numbers it, if it has such a thing.
    pub fn twin(&self, figure: Figure) -> Option<Figure> { record::twins::figure(self.sight, &self.other()?.sight, figure) }
    /// How far chance alone spreads a figure, month by month. The coin histories are asked by
    /// the number a thing has in the history without the edits. That is this one while it is
    /// on show, and otherwise the one beside it.
    pub fn shade(&self, figure: Figure) -> Vec<(Day, f32, f32)> {
        let standing = &self.run.standing;
        let there = if standing.shown == standing.played { self.twin(figure) } else { Some(figure) };
        there.map_or_else(Vec::new, |f| self.run.player.shade(f))
    }
    /// What a figure was so many years ago.
    pub fn ago(&self, figure: Option<Figure>, years: i32) -> Option<f64> {
        let day = self.day() - years * calendar::DAYS_IN_YEAR;
        if self.record.first().is_none_or(|f| f > day) { return None; }
        let history = self.run.read.as_ref().map_or(0, |r| r.history.0);
        self.run.lines.value(history, self.record, figure?, day).map(f64::from)
    }

    pub fn good_at(&self, good: GoodId, town: Option<TownId>) -> At {
        let ware = self.facts().find.good_ware[good];
        match town { Some(t) => At::TownWare(t, ware), None => At::Ware(ware) }
    }
    /// What a measure of a good is counted in: pounds a tonne for wheat, pounds each for shoes.
    pub fn unit_of(&self, names: &[&str], good: GoodId) -> Unit {
        self.good_figure(names, good, None).map_or(Unit::OfGood, |f| f.measure.unit_at(f.at, self.facts()))
    }
    /// How many of what an amount of it is written in one measure of a good is: a thousand cubic metres of gas, and one of everything else. Whoever types an amount types what he reads.
    pub fn written(&self, good: GoodId) -> f64 { self.unit_of(figures::MADE, good).written().0 }
    pub fn good_figure(&self, names: &[&str], good: GoodId, town: Option<TownId>) -> Option<Figure> { figures::figure(names, self.good_at(good, town)) }

    /// A term with its sentence and, where the record keeps it, its line.
    pub fn figure(&self, names: &[&str], at: At) -> Option<Figure> { figures::figure(names, at) }
}

/// The panels of the frame, by the size of the window.
pub(crate) struct Room { pub find: Rect, pub rail: Rect, pub panel: Rect, pub date: Rect, pub maps: Rect, pub foot: Rect, pub graph: Rect }

impl State {
    /// With letters twice as large a small window has no room for the maps beside a panel. They
    /// come back as soon as the panel is closed.
    pub fn maps_shown(&self, run: &Running) -> bool {
        let room = self.room(run.graph_out);
        run.maps_out && (run.side.is_none() || room.maps.x - (room.panel.x + room.panel.w) > 60.0 || self.size[1] < 500.0)
    }

    pub fn room(&self, graph: bool) -> Room {
        let [w, h] = self.size;
        // Everything fits a window of 1280 by 720, and larger letters take more of it.
        let k = self.settings.text.clamp(1.0, 2.0);
        let gap = 12.0;
        let foot = 34.0 * k + 16.0;
        let low = h - gap - foot;
        let grown = if graph { (h * 0.24 * k.sqrt()).clamp(130.0, 320.0) } else { 0.0 };
        let over = low - gap - if graph { grown + 8.0 } else { 0.0 };
        // The date with its day, and the speed between its two buttons, have to stand on a line.
        let side = (270.0 * k).min((w * 0.36).max(270.0));
        // With large letters the rail keeps to its pictures.
        let rail = if self.words_on_rail() { 88.0 * k.sqrt() } else { 60.0 * k };
        // A tree and a picture of flows are pictures, and want more room than a list does. A
        // wide window has some to give to lists as well.
        let wide = match self.run.as_ref().and_then(|r| r.side) {
            Some(Side::Page(Page::Ideas)) if self.put("ideas.as") != "lines" => 814.0,
            Some(Side::Making(_)) => 600.0,
            // Shelves on the left and one large graph: as much as there is.
            Some(Side::Figures) => 1240.0,
            _ => 450.0 * (w / 1280.0).clamp(1.0, 1.2),
        };
        let panel = (wide * k).min(w - side - rail - 4.0 * gap).max(300.0);
        let find = 28.0 * k + 8.0;
        let top = gap + find + 8.0;
        // A slider for the season and one for the hour open under the date while either is held.
        let held = self.run.as_ref().map_or(0, |r| u8::from(r.season.is_some()) + u8::from(r.hour.is_some()));
        // And a line of its own says so where the seasons are turned round.
        let south = self.run.as_ref().and_then(|r| r.sight.as_ref()).is_some_and(|s| s.land.region.middle.lat < 0.0);
        let date = (128.0 + 32.0 * f32::from(held) + if south { 22.0 } else { 0.0 }) * k;
        Room {
            find: Rect { x: gap, y: gap, w: (rail + 8.0 + 200.0 * k).min(w * 0.4), h: find },
            rail: Rect { x: gap, y: top, w: rail, h: over - top },
            panel: Rect { x: gap + rail + 8.0, y: top, w: panel, h: over - top },
            date: Rect { x: w - gap - side, y: gap, w: side, h: date },
            maps: Rect { x: w - gap - side, y: gap + date + 8.0, w: side, h: over - (gap + date + 8.0) },
            foot: Rect { x: gap, y: low, w: w - 2.0 * gap, h: foot },
            graph: Rect { x: gap, y: low - 8.0 - grown, w: w - 2.0 * gap, h: grown },
        }
    }
    /// The panel is so low, under large letters or over an open graph, that a list with lines above it would have next to no room left.
    pub fn is_low(&self, graph: bool) -> bool { self.room(graph).panel.h / self.settings.text.max(1.0) <= 440.0 }
    /// How wide the panel is inside, beside its scroll bar, in points at the usual size of text.
    pub fn panel_inside(&self, graph: bool) -> f32 { self.room(graph).panel.w / self.settings.text.max(1.0) - 35.0 }
    pub fn words_on_rail(&self) -> bool { self.settings.text < 1.4 }
    /// A page of its own in the middle of the window.
    pub fn middle(&self, wide: f32, high: f32) -> Rect {
        let [w, h] = self.size;
        let (wide, high) = (wide.min(w - 24.0), high.min(h - 24.0));
        Rect { x: (w - wide) / 2.0, y: (h - high) / 2.0, w: wide, h: high }
    }
}

/// A list with lines above it. They stay where they are while it scrolls; where the panel is too low for that, all of it scrolls together.
pub(crate) fn over_a_list(c: &Ctx, name: &str, mut above: Vec<E>, list: E) -> E {
    let low = c.st.is_low(c.run.graph_out);
    above.push(if low { list } else { fill(list) });
    let all = column(6.0, above);
    if low { scroll(name, all) } else { all }
}

/// How many of these headings find room beside a name so wide, in columns that are all as wide as the widest of them, and how wide each
/// is then. Columns stand four points apart.
pub(crate) fn columns_beside(c: &Ctx, name: f32, heads: &[String]) -> (usize, f32) {
    // A point less than there is, or the last would fall down a line for a hair.
    let room = c.st.panel_inside(c.run.graph_out) - 1.0 - name;
    let needs = |n: usize| heads[..n].iter().map(|h| c.st.ruler.wide(h, ui::TextLook::Faint).ceil()).fold(30.0, f32::max) + 4.0;
    let many = (1..=heads.len()).rev().find(|n| needs(*n) * *n as f32 <= room).unwrap_or(1);
    (many, room / many as f32 - 4.0)
}

pub(crate) fn place(at: Rect, el: E) -> Place<Act> { Place { at, el, shown: 1.0, named: None } }

/// The pages of the rail, with the pictures beside their names.
pub(crate) const RAIL: [(Page, &str); 7] = [
    (Page::Goods, "page.goods"),
    (Page::Towns, "page.towns"),
    (Page::People, "page.people"),
    (Page::Ideas, "page.ideas"),
    (Page::Money, "page.money"),
    (Page::Government, "page.government"),
    (Page::News, "page.news"),
];
pub(crate) const FOOT: [(Page, &str); 2] = [(Page::Edits, "page.edits"), (Page::Rules, "page.rules")];

pub(crate) fn page_word(page: Page) -> &'static str { RAIL.iter().chain(&FOOT).find(|p| p.0 == page).map_or("page.goods", |p| p.1) }

// ---------------------------------------------------------------- what the door hands through

impl State {
    pub(crate) fn heard(&self) -> scene::Heard {
        let run = if self.at == Where::Game { self.run.as_ref() } else { self.behind.run.as_ref() };
        let Some(run) = run else { return scene::Heard::default() };
        let Some(sight) = &run.sight else { return scene::Heard::default() };
        let heard = run.stage.heard(sight, &run.camera.now);
        // The stage knows the month, and here one knows the hour of it: between two showers nobody hears rain.
        let rain = sky(sight, &run.camera.now, run.light(), self.clock).rain;
        scene::Heard { rain: if heard.rain > 0.0 { rain } else { 0.0 }, ..heard }
    }

    pub(crate) fn show_at(&mut self, eye: scene::Eye, views: Vec<views::Chosen>, page: Option<Page>, day: Option<Day>) {
        let Some(run) = &mut self.run else { return };
        run.camera.set(eye);
        run.views = views;
        run.side = page.map(Side::Page);
        run.choice.day = day;
        run.look_at(day);
        self.at = Where::Game;
    }

    pub(crate) fn is_ready(&self) -> bool {
        match self.at {
            Where::Game => self.run.as_ref().is_some_and(|r| {
                let wanted = r.choice.day.is_none_or(|d| (r.day() - d).abs() <= calendar::DAYS_IN_YEAR);
                let month = r.standing.earlier.is_none_or(|e| e.coming.is_none());
                r.ready() && r.read.is_some() && wanted && month && r.stage.waiting() == 0 && (r.playing() || !r.stage.holds_back()) && r.standing.busy.is_none()
            }),
            Where::Planets | Where::Beginning => self.globe.shown().is_some() && !self.globe.busy(),
            Where::Loading => false,
            // Behind these a region lives, or a planet turns. Its years fly by, so the land is
            // never quite done.
            _ => self.facts().is_some() && !self.behind.waits() && match self.behind.run.as_ref().or(self.run.as_ref()) {
                Some(r) => r.ready() && r.stage.patches().len() > 8,
                None => self.globe.shown().is_some() && !self.globe.busy(),
            },
        }
    }

    pub(crate) fn waits_for(&self) -> String {
        let mut all = vec![format!("{:?}", self.at)];
        if self.facts().is_none() { all.push("the physics".to_string()); }
        if self.globe.busy() { all.push("a planet".to_string()); }
        if self.behind.waits() { all.push("the game behind the page".to_string()); }
        if let Some(r) = self.run.as_ref().or(self.behind.run.as_ref()) {
            if !r.ready() { all.push("the region".to_string()); }
            if r.read.is_none() { all.push("a first reading".to_string()); }
            if let Some(d) = r.choice.day { all.push(format!("day {} while {} is on show", d.0, r.day().0)); }
            if let Some(share) = r.standing.earlier.and_then(|e| e.coming) { all.push(format!("a month that is lived again {share:.2}")); }
            if r.stage.waiting() > 0 { all.push(format!("{} patches of land", r.stage.waiting())); }
            if let Some((said, share)) = &r.standing.busy { all.push(format!("{} {share}", self.say(said))); }
        }
        all.join(", ")
    }
}
