//! The game at hand: the player behind it, the region on show, what is chosen, which maps
//! lie over it, and what the pages have worked out of the last month.
//!
//! The land shows every month as soon as it is there, and every week while the years run slowly. The panels read one that is changed
//! no more than twice a second, so that they can be read while the years fly.

use crate::act::Side;
use crate::area::Area;
use crate::camera::{Camera, FIELD, Follow};
use crate::figures::Lines;
use crate::given::Given;
use crate::later::{Come, Later, take};
use crate::pages;
use crate::tool::{Placing, Preview, Tool};
use crate::{Choice, Page, inks, twins};
use base::*;
use board::Thing;
use game::{Game, HistoryId, HistoryWhat, Order, Player, Speed, Standing};
use record::{Item, Record, Sight};
use scene::{Layer, SliceFace, Stage, When};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use views::{Asked, Chosen, KeyCard};

/// What the panels read from. Changes as a whole.
pub(crate) struct Reading {
    pub number: u64,
    pub sight: Arc<Sight>,
    pub record: Arc<Record>,
    pub history: HistoryId,
    pub other: Option<Other>,
    /// What the player calls rivers, roads and hills.
    pub given: Given,
}

/// The history played beside this one.
#[derive(Clone)]
pub(crate) struct Other { pub id: HistoryId, pub sight: Arc<Sight>, pub record: Arc<Record> }

/// What lies beyond the line across the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Beside { Year(Day), Good(GoodId), History }

/// Something a page worked out, held until the next reading or until it is asked of
/// something else.
pub(crate) struct Once<T> { at: RefCell<Option<(u64, u64, Arc<T>)>> }
impl<T> Default for Once<T> { fn default() -> Self { Once { at: RefCell::new(None) } } }
impl<T> Once<T> {
    pub fn get(&self, number: u64, of: u64, make: impl FnOnce() -> T) -> Arc<T> {
        if let Some((n, o, it)) = &*self.at.borrow()
            && *n == number
            && *o == of
        {
            return it.clone();
        }
        let it = Arc::new(make());
        *self.at.borrow_mut() = Some((number, of, it.clone()));
        it
    }
}

/// What the pages worked out of the last reading.
#[derive(Default)]
pub(crate) struct Worked {
    pub goods: Once<Vec<pages::goods::GoodRow>>,
    /// What each good usually costs, for a year at a time.
    pub steady: Once<BTreeMap<WareId, f64>>,
    pub towns: Once<Vec<pages::towns::TownRow>>,
    pub people: Once<pages::people::Folk>,
    /// All who live here, in town and country, and how many of them in the streets of a town.
    pub heads: Once<[u32; 2]>,
    pub ideas: Once<Vec<pages::ideas::Stand>>,
    pub making: Once<views::graphs::Plotted>,
    /// Years in which the country made less than in the year before.
    pub hard: Once<Vec<(Day, Day)>>,
    pub outward: Once<views::graphs::Plotted>,
    pub graph: Once<views::graphs::Plotted>,
    pub money: Once<pages::money::Sums>,
    /// Each works that stands by itself, with what it is measured by.
    pub works: Once<Vec<pages::works_list::WorksRow>>,
    pub good: Once<pages::good_card::OfGood>,
    /// The record up to the day looked at.
    pub so_far: Once<Record>,
    pub news: Once<Vec<Item>>,
    pub failed: Once<pages::money::Failed>,
    pub story: Once<record::Story>,
    pub pointed: Once<Vec<String>>,
    pub saving: pages::card_way::Reckoned,
    pub gave_up: Once<Vec<record::GaveUp>>,
    pub area: Once<[f64; crate::area::SUMS.len()]>,
    pub area_lines: pages::area::Lines,
    pub chronicle: Once<Option<record::Chronicle>>,
    /// What a century is asked for first, each then and now, and what it is counted out of.
    pub front: Once<Vec<(record::Beside, Option<record::Beside>)>>,
}

/// An item of the news on its way across the edge of the map.
pub(crate) struct Slide { pub item: Item, pub since: f64 }

pub(crate) struct Cut {
    pub face: Option<SliceFace>,
    coming: Option<Later<SliceFace>>,
    /// Where the last one asked for was laid.
    asked: Option<([f64; 2], f64, f32, Day)>,
    /// How many times too deep it is drawn; nought for as many as fill the face.
    pub times: f32,
    pub unknown_too: bool,
}

/// A name on the land is there by degrees, and goes by degrees: 0 to 1.
#[derive(Default)]
pub(crate) struct Names { pub here: Vec<(scene::Label, f32)>, pub at: f64 }

pub(crate) struct Running {
    pub player: Player,
    pub game: Arc<Game>,
    pub standing: Standing,
    pub sight: Option<Arc<Sight>>,
    pub read: Option<Reading>,
    read_at: f64,
    pub lines: Lines,
    pub worked: Worked,
    /// When its picture for the list of kept games was last taken.
    pub pictured: Option<f64>,

    pub stage: Stage,
    /// The names on the land in the last picture, and how far each had come or gone.
    pub names: RefCell<Names>,
    pub camera: Camera,
    pub choice: Choice,
    pub side: Option<Side>,
    pub before: Vec<(Option<Side>, Choice)>,
    /// Goods followed one step at a time, in the order they were come to.
    pub chain: Vec<GoodId>,
    /// Where the last click fell, and what was moving there.
    pub spot: Option<Spot>,
    pub mover: Option<Follow>,

    pub views: Vec<Chosen>,
    pub layers: Vec<Layer>,
    pub keys: Vec<KeyCard>,
    pub keys_beside: Vec<KeyCard>,
    /// What the maps were last laid for: both histories, the height, and what was chosen.
    laid: Option<([usize; 2], i32, Vec<Chosen>, Option<Beside>, i32)>,
    laid_at: f64,
    /// How many metres a point of the window was when they were laid. Lines and discs have their places by it, so whoever asks what lies under the
    /// pointer goes by the same.
    pub(crate) laid_by: f64,
    /// Whose outline lies over the maps, in which sight it was found, and whether there was
    /// one. If so it is the last of the `layers`.
    marked: Option<(Arc<Sight>, Thing, bool)>,
    pub beside: Option<Beside>,
    /// The region in the year that lies beyond the line, once it has been put together.
    beyond_year: Option<(Day, Arc<Sight>)>,
    coming_year: Option<(Day, Later<Arc<Sight>>)>,
    /// How far across the window the line between two maps stands.
    pub parted: f32,
    pub cut: Option<Cut>,
    pub hidden: bool,
    pub maps_out: bool,

    pub season: Option<f32>,
    /// The hour of the day whose light lies over the land. None: as the pace has it.
    pub hour: Option<f32>,
    pub pace: crate::pace::Pace,
    pub speed: Speed,
    /// The year the timeline is being pulled to, while the button is held.
    pub pulled: Option<f64>,
    pub over_and_over: Option<(Day, Day)>,
    over_at: f64,
    asked_day: Option<Day>,

    pub pins: Vec<Thing>,
    pub span: Option<i32>,
    pub by_ratio: bool,
    pub graph_out: bool,

    pub tool: Option<Tool>,
    pub placing: Option<Placing>,
    /// What was drawn round on the map.
    pub area: Option<Arc<Area>>,
    pub preview: Option<Preview>,
    pub edit_day: Option<Day>,

    pub slides: Vec<Slide>,
    /// Good news and bad that have slid in, to be heard.
    pub rings: Vec<&'static str>,
    pub great: Vec<Item>,
    great_of: Option<i32>,
    great_at: f64,
    told_to: Option<Day>,
    pub writing: Option<String>,
    pub note_picture: bool,
    pub surprise: Option<pages::surprise::Asked>,
    /// The region's story has been opened by itself once.
    pub ended: bool,
}

impl Running {
    /// `speed` is how fast it will run once somebody lets it.
    pub fn new(player: Player, stage: Stage, shape: f32, speed: Speed) -> Running {
        let game = player.game();
        let standing = player.standing();
        let b = game.region.outline.bounds();
        let half = [f64::from(b.hi.x - b.lo.x) / 200.0, f64::from(b.hi.y - b.lo.y) / 200.0];
        Running {
            player,
            game,
            standing,
            sight: None,
            read: None,
            read_at: -10.0,
            lines: Lines::default(),
            worked: Worked::default(),
            stage,
            names: RefCell::default(),
            camera: Camera::over([half[0].max(1000.0), half[1].max(1000.0)], shape),
            choice: Choice::default(),
            side: None,
            before: Vec::new(),
            chain: Vec::new(),
            spot: None,
            mover: None,
            views: Vec::new(),
            layers: Vec::new(),
            keys: Vec::new(),
            keys_beside: Vec::new(),
            laid: None,
            laid_at: -10.0,
            laid_by: 1.0,
            marked: None,
            beside: None,
            beyond_year: None,
            coming_year: None,
            parted: 0.5,
            cut: None,
            hidden: false,
            maps_out: true,
            season: None,
            hour: None,
            pace: crate::pace::Pace::default(),
            speed,
            pulled: None,
            over_and_over: None,
            over_at: 0.0,
            asked_day: None,
            pins: Vec::new(),
            span: None,
            by_ratio: false,
            graph_out: false,
            tool: None,
            placing: None,
            area: None,
            preview: None,
            edit_day: None,
            slides: Vec::new(),
            rings: Vec::new(),
            great: Vec::new(),
            great_of: None,
            great_at: -10.0,
            told_to: None,
            writing: None,
            note_picture: true,
            surprise: None,
            ended: false,
            pictured: None,
        }
    }

    pub fn ready(&self) -> bool { self.sight.is_some() }
    pub fn playing(&self) -> bool { self.standing.playing.is_some() }
    /// The day on show: an earlier one while somebody looks back.
    pub fn day(&self) -> Day { self.sight.as_ref().map_or(self.standing.day, |s| s.day) }
    /// The day it is, for the date and the light. The region is put up once a week or a month, and the world is as much further on; the
    /// calendar and the sun go on by the day, and do not stand still until the next one comes.
    pub fn today(&self) -> Day {
        let shown = self.day();
        if self.standing.looking_at.is_some() { return shown; }
        let lived = self.standing.histories.iter().find(|h| h.0 == self.standing.shown).map_or(shown, |h| h.2);
        // Years that are lived again run up from behind, and so do those that whoever writes the record has still to put up.
        lived.clamp(shown, shown + 31)
    }
    pub fn order(&self, order: Order) { self.player.order(order) }
    /// Is an earlier year being fetched, a cut laid, a line looked for?
    pub fn waits(&self) -> bool {
        self.standing.busy.is_some()
            || self.read.is_none()
            || self.cut.as_ref().is_some_and(|c| c.coming.is_some())
            || self.preview.as_ref().is_some_and(|p| p.coming.is_some())
            || self.coming_year.is_some()
            || self.worked.saving.waits()
            || self.worked.area_lines.waits()
            || self.standing.earlier.is_some_and(|e| e.coming.is_some())
            || self.asked_day.is_some_and(|d| (self.day() - d).abs() > calendar::DAYS_IN_YEAR)
    }

    /// Asks for another day to look at, once.
    pub fn look_at(&mut self, day: Option<Day>) {
        let day = day.filter(|d| *d < self.standing.day);
        // If the past has run on since, it is turned back to the same day again.
        if self.asked_day == day && self.standing.looking_at == day { return; }
        self.asked_day = day;
        self.player.order(Order::LookAt(day));
    }

    /// The player turns to another day. What was to be done so many years later was meant from
    /// the day that was on show.
    pub fn turn_to_day(&mut self, day: Option<Day>) {
        self.edit_day = None;
        self.look_at(day);
    }

    /// Takes in what the world has done since the last picture. True if a new month is on
    /// show, or the history beside this one has come further.
    pub fn refresh(&mut self, clock: f64, settings: &crate::Settings) -> bool {
        self.standing = self.player.standing();
        if let Some(speed) = self.standing.playing { self.speed = speed; }
        let sight = self.player.sight();
        let new = match (&sight, &self.sight) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            (Some(_), None) => true,
            _ => false,
        };
        if sight.is_some() { self.sight = sight; }
        self.go_over_and_over(clock);
        let Some(sight) = self.sight.clone() else { return false };

        let shown = self.standing.shown;
        let turned = self.read.as_ref().is_some_and(|r| r.history != shown);
        let stale = self.read.as_ref().is_none_or(|r| !Arc::ptr_eq(&r.sight, &sight)) || turned;
        // The other history is lived behind this one, and goes on while this one rests.
        let other = self.other_history(shown);
        let caught_up = self.read.as_ref().is_some_and(|r| match (&other, &r.other) {
            (Some(a), Some(b)) => a.id != b.id || !Arc::ptr_eq(&a.sight, &b.sight),
            (a, b) => a.is_some() != b.is_some(),
        });
        let flying = self.playing() && self.pulled.is_none();
        let taken = (stale && !flying) || ((stale || caught_up) && clock - self.read_at > 0.45);
        if taken {
            self.read_at = clock;
            self.game = self.player.game();
            let record = self.player.record();
            let back = self.read.as_ref().is_some_and(|r| record.last() < r.record.last());
            // A month of a year long gone may have come into it, or have left it again.
            let other_months = self.standing.earlier.is_some() && self.read.as_ref().is_some_and(|r| !Arc::ptr_eq(&r.record, &record));
            if other_months && !turned && !back { self.lines.forget(); }
            if turned || back {
                self.lines.forget();
                self.great.clear();
                self.great_of = None;
                self.told_to = None;
                if let Some(was) = self.read.as_ref().map(|r| r.sight.clone()) { self.carry_over(&was, &sight, !turned); }
            }
            let number = self.read.as_ref().map_or(1, |r| r.number + 1);
            let given = Given::of(self.game.history(shown).map_or(&[], |h| &h.edits), &sight.land, sight.day);
            self.read = Some(Reading { number, sight, record, history: shown, other, given });
            self.hear_news(clock, settings);
        }
        // An edit or a note is there at once, also while the years stand still.
        let game = self.player.game();
        let changed = !Arc::ptr_eq(&game, &self.game);
        if changed {
            self.game = game;
            if let Some(read) = &mut self.read {
                read.number += 1;
                read.given = Given::of(self.game.history(read.history).map_or(&[], |h| &h.edits), &read.sight.land, read.sight.day);
            }
        }
        new || changed || (taken && caught_up)
    }

    /// Another past is on show, in which a number may name another town than before. What was
    /// chosen is looked for by its key and let go where it is not found. Where the same history
    /// is lived `again`, what has no such number yet is still on its way.
    fn carry_over(&mut self, was: &Sight, now: &Sight, again: bool) {
        let find = |thing: Thing| twins::thing(was, now, thing).or_else(|| (again && twins::is_to_come(now, thing)).then_some(thing));
        let town = |t: TownId| match find(Thing::Town(t)) { Some(Thing::Town(t)) => Some(t), _ => None };
        let side = |side: Side| match side {
            Side::Thing(t) => find(t).map(Side::Thing),
            Side::Story(t) => find(t).map(Side::Story),
            Side::Making(Some(t)) => town(t).map(|t| Side::Making(Some(t))),
            other => Some(other),
        };
        self.side = self.side.and_then(side);
        self.choice.place = self.choice.place.and_then(find);
        for (panel, choice) in &mut self.before {
            *panel = panel.and_then(side);
            choice.place = choice.place.and_then(find);
        }
        self.pins = self.pins.iter().filter_map(|p| find(*p)).collect();
        for v in &mut self.views { v.town = v.town.and_then(town); }
        self.tool = self.tool.take().filter(|t| find(t.thing) == Some(t.thing));
        // An area is known by its edge. The ground in it was cut up otherwise here.
        let present = self.player.present();
        self.area = self.area.take().and_then(|a| Area::of(&a.edge.0, present.as_deref().unwrap_or(now))).map(Arc::new);
        self.mover = None;
        self.camera.follow = None;
        self.slides.clear();
    }

    /// The region without the edits, if it is being played beside this one; and while that
    /// one is on show, the played one.
    fn other_history(&self, shown: HistoryId) -> Option<Other> {
        self.standing.compared_since?;
        let without = self.standing.histories.iter().rev().find(|h| h.1 == HistoryWhat::Without).map(|h| h.0)?;
        let id = if shown == without { self.standing.played } else { without };
        Some(Other { id, sight: self.player.sight_of(id)?, record: self.player.record_of(id)? })
    }

    // ---------------------------------------------------------------- news

    fn hear_news(&mut self, clock: f64, settings: &crate::Settings) {
        let Some(read) = &self.read else { return };
        let to = read.sight.day;
        // The few of each decade that a history would keep. They are asked for anew once a
        // year, for while a decade lasts a greater thing can still take a lesser one's place.
        let live = self.standing.looking_at.is_none();
        if live && self.great_of != Some(to.year()) && clock - self.great_at > 1.5 {
            self.great = read.record.greats();
            self.great_of = Some(to.year());
            self.great_at = clock;
        }
        // Looking back, nothing happens that has not happened before.
        if !live { return; }
        // What has happened by the time the clock stands still is told when it goes on.
        let playing = self.standing.playing.is_some();
        let from = self.told_to;
        if playing || from.is_none_or(|f| f > to) { self.told_to = Some(to); }
        // On the first evening of a country the paper says who lives here, though the clock stands still.
        let begins = from.is_none() && read.record.first() == Some(to);
        let from = if begins { Some(to - 1) } else { from.filter(|f| *f < to && playing) };
        let Some(from) = from else { return };
        let mut fresh = read.record.news(from, to);
        // The page begins with the newest, and here the first stands on top.
        if begins { fresh.reverse(); }
        for item in fresh {
            if item.slides && settings.news.iter().any(|k| k == pages::news::kind(item.what)) {
                self.rings.extend(pages::news::rings(item.what));
                self.slides.push(Slide { item, since: clock });
            }
        }
        // Three fit beside the panel; the oldest makes room.
        let much = self.slides.len().saturating_sub(3);
        self.slides.drain(..much);
    }

    // ---------------------------------------------------------------- maps

    /// The region that lies beyond the line, where that is another year.
    pub fn sight_beyond(&self) -> Option<&Sight> { self.beyond_year.as_ref().map(|b| &*b.1) }

    /// The region in another year for the map beyond the line: the present with everything put back
    /// that is written down of that year. It takes a moment, and until then nothing lies there that
    /// would be of another day.
    fn year_beyond(&mut self) -> Option<Arc<Sight>> {
        let Some(Beside::Year(day)) = self.beside else { (self.beyond_year, self.coming_year) = (None, None); return None };
        if let Some((of, later)) = &self.coming_year {
            match later.come() {
                Come::NotYet => {}
                Come::Here(sight) => { self.beyond_year = Some((*of, sight)); self.coming_year = None; }
                Come::Never => self.coming_year = None,
            }
        }
        if let Some((_, sight)) = self.beyond_year.as_ref().filter(|b| b.0 == day) { return Some(sight.clone()); }
        if self.coming_year.as_ref().is_none_or(|c| c.0 != day)
            && let Some(present) = self.player.present()
        {
            let record = self.player.record();
            self.coming_year = Some((day, Later::start(move || Arc::new(record.sight_of(&present, day)))));
        }
        None
    }

    /// Lays the views anew when the month, the choice or the height of the eye has changed.
    pub fn lay(&mut self, clock: f64, high_points: f32) {
        let Some(sight) = self.sight.clone() else { return };
        if self.views.is_empty() {
            // Without a view there may still be the outline of what is chosen, and it stays.
            if self.laid.take().is_some() {
                self.layers.clear();
                self.marked = None;
                self.keys.clear();
                self.keys_beside.clear();
            }
            return;
        }
        // Lines and discs are measured in points, so they are laid again when one has come
        // nearer by about a quarter.
        let metres_a_point = 2.0 * self.camera.now.far * f64::from((FIELD / 2.0).tan()) / f64::from(high_points.max(1.0));
        let near = (metres_a_point.max(1e-3).ln() * 4.0).round() as i32;
        let other = self.read.as_ref().and_then(|r| r.other.clone());
        let there = self.year_beyond();
        let of = [Arc::as_ptr(&sight) as usize, there.as_ref().or(other.as_ref().map(|o| &o.sight)).map_or(0, |s| Arc::as_ptr(s) as usize)];
        let key = (of, near, self.views.clone(), self.beside, (self.parted * 500.0) as i32);
        if self.laid.as_ref() == Some(&key) { return; }
        let only_time = self.laid.as_ref().is_some_and(|l| l.2 == key.2 && l.3 == key.3 && l.4 == key.4);
        if only_time && clock - self.laid_at < 0.2 { return; }
        let record = self.player.record();
        let beyond = other.as_ref().map(|o| (&*o.sight, &*o.record));
        // Side by side two histories are shown on the last day that both have come to, or the
        // years between them would look like what the change did.
        let day = match (self.beside, beyond) {
            (Some(Beside::History), Some((there, _))) if sight.day - there.day > 31 => there.day,
            _ => sight.day,
        };
        let asked: Vec<Asked> = self
            .views
            .iter()
            .map(|chosen| Asked { chosen, sight: &sight, record: &record, other: beyond, day, metres_a_point })
            .collect();
        match self.beside {
            None => {
                let (layers, keys) = views::lay(&asked);
                self.layers = layers;
                self.keys = keys;
                self.keys_beside.clear();
            }
            Some(beside) => {
                let changed: Vec<Chosen> = self
                    .views
                    .iter()
                    .map(|v| match beside {
                        Beside::Good(g) if v.ware.is_some() => Chosen { ware: Some(sight.facts.find.good_ware[g]), ..v.clone() },
                        _ => v.clone(),
                    })
                    .collect();
                let right: Vec<Asked> = changed
                    .iter()
                    .map(|chosen| {
                        let here = (&*sight, &*record);
                        match (beside, beyond) {
                            (Beside::Year(day), _) => Asked { chosen, sight: there.as_deref().unwrap_or(here.0), record: here.1, other: beyond, day, metres_a_point },
                            // Over there this history is the other one.
                            (Beside::History, Some((s, r))) => {
                                let day = if s.day - sight.day > 31 { sight.day } else { s.day };
                                Asked { chosen, sight: s, record: r, other: Some(here), day, metres_a_point }
                            }
                            _ => Asked { chosen, sight: here.0, record: here.1, other: beyond, day: sight.day, metres_a_point },
                        }
                    })
                    .collect();
                let (layers, keys, there) = views::beside(&asked, &right, self.parted);
                self.layers = layers;
                self.keys = keys;
                self.keys_beside = there;
            }
        }
        // The outline went with the old layers.
        self.marked = None;
        self.laid = Some(key);
        self.laid_at = clock;
        self.laid_by = metres_a_point;
    }

    /// Puts a line round what is chosen where that is ground, or a line on it. What has walls
    /// or wheels the drawing marks by itself. The outline lies over whatever the views lay, and
    /// over the bare land. Call it after [`Running::lay`].
    pub fn mark(&mut self, chosen: Option<Thing>) {
        use Thing::{Bed, Lake, Link, Project, Reach, Site, Street, Town};
        let chosen = chosen.filter(|t| matches!(t, Town(_) | Site(_) | Street(_) | Link(_) | Bed(_) | Reach(_) | Lake(_) | Project(_)));
        let still = match (&self.marked, chosen, &self.sight) {
            (Some((then, of, _)), Some(thing), Some(now)) => *of == thing && Arc::ptr_eq(then, now),
            (marked, chosen, _) => marked.is_none() && chosen.is_none(),
        };
        if still { return; }
        if let Some((.., true)) = self.marked.take() { self.layers.pop(); }
        let (Some(thing), Some(sight)) = (chosen, self.sight.clone()) else { return };
        // A road is marked from town to town, as its card tells of it.
        let all = match thing { Link(l) => pages::card_way::marked(&sight, l).into_iter().map(Link).collect(), other => vec![other] };
        let rings: Vec<(Ring, scene::Colour)> = all.into_iter().flat_map(|t| scene::outline(&sight, t)).map(|r| (r, inks::orange())).collect();
        let any = !rings.is_empty();
        if any { self.layers.push(Layer::Borders { rings }); }
        self.marked = Some((sight, thing, any));
    }

    /// What lies over the land, with the outline of what is chosen or without it.
    pub fn over_the_land(&self, marked: bool) -> &[Layer] {
        let outline = matches!(self.marked, Some((.., true)));
        let last = self.layers.len().saturating_sub(usize::from(outline && !marked));
        &self.layers[..last]
    }

    /// Puts a view on, and takes off whatever it cannot lie over.
    pub fn put_on(&mut self, chosen: Chosen) {
        if let Some(same) = self.views.iter().position(|v| *v == chosen) {
            self.views.remove(same);
            return;
        }
        let mut go = views::gives_way(&self.views, chosen.view);
        go.sort_unstable();
        for n in go.into_iter().rev() {
            if n < self.views.len() { self.views.remove(n); }
        }
        self.views.push(chosen);
    }

    /// A view as it would be put on now: about the chosen good, town and idea.
    pub fn plain(&self, view: views::ViewId) -> Chosen {
        use views::Needs;
        let mut c = Chosen::plain(view);
        let facts = self.sight.as_ref().map(|s| &s.facts);
        let ware = self.choice.good.and_then(|g| facts?.find.good_ware.get(g).copied());
        let town = match self.choice.place { Some(Thing::Town(t)) => Some(t), _ => None };
        let largest = || self.sight.as_ref().and_then(|s| s.board.towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0));
        match view.view().needs {
            Needs::Good => c.ware = ware,
            Needs::Idea => c.idea = self.choice.idea,
            Needs::Town => c.town = town.or_else(largest),
            Needs::GoodAndTown => { c.ware = ware; c.town = town.or_else(largest); }
            Needs::GroupOfPeople => c.lives_on = Some(board::LivesOn::Shopwork),
            Needs::WayKind | Needs::Nothing => {}
        }
        c
    }

    /// Another good, town or idea was chosen, and the maps turn to it.
    pub fn turn_maps(&mut self) {
        use views::Needs;
        let good = self.choice.good.and_then(|g| self.sight.as_ref()?.facts.find.good_ware.get(g).copied());
        let town = match self.choice.place { Some(Thing::Town(t)) => Some(t), _ => None };
        for v in &mut self.views {
            let needs = v.view.view().needs;
            if matches!(needs, Needs::Good | Needs::GoodAndTown) && good.is_some() { v.ware = good; }
            if matches!(needs, Needs::Town | Needs::GoodAndTown) && town.is_some() { v.town = town; }
            if needs == Needs::Idea && self.choice.idea.is_some() { v.idea = self.choice.idea; }
        }
    }

    /// Moves the eye a step on, and never into a hill.
    pub fn step(&mut self, seconds: f32, clock: f32) -> bool {
        self.stage.cut_open(self.cut.is_some());
        let (stage, sight) = (&self.stage, self.sight.as_deref());
        self.camera.step(seconds, clock, &|eye| sight.map_or(0.0, |s| stage.least_tip(s, eye)))
    }

    // ---------------------------------------------------------------- the cut

    pub fn open_cut(&mut self, open: bool) {
        self.cut = open.then(|| Cut { face: None, coming: None, asked: None, times: 0.0, unknown_too: false });
    }

    /// The cut runs across the middle of the view, moves as it moves and turns as it turns.
    pub fn cut_on(&mut self) {
        let (Some(cut), Some(sight)) = (&mut self.cut, &self.sight) else { return };
        if let Some(face) = take(&mut cut.coming) { cut.face = Some(face); }
        let eye = self.camera.now;
        // It goes along with the eye by less than a dot at a time. By a hundredth of the distance one saw it jump.
        let moved = cut.asked.is_none_or(|(at, far, turn, day)| {
            (at[0] - eye.at[0]).hypot(at[1] - eye.at[1]) > eye.far * 0.0006 || (far / eye.far).ln().abs() > 0.001 || (turn - eye.turn).abs() > 0.001 || day != sight.day
        });
        if !moved || cut.coming.is_some() { return; }
        cut.asked = Some((eye.at, eye.far, eye.turn, sight.day));
        let (sight, times, unknown) = (sight.clone(), cut.times, cut.unknown_too);
        let ([from, to], deep, times) = cut_of(&eye, times);
        cut.coming = Some(Later::start(move || scene::slice(&sight, from, to, deep, times, unknown)));
    }
    /// The switch or the depth was changed: cut again.
    pub fn cut_again(&mut self) { if let Some(cut) = &mut self.cut { cut.asked = None; } }

    // ---------------------------------------------------------------- time

    /// A stretch of years played over and over, a year in about a quarter of a second.
    fn go_over_and_over(&mut self, clock: f64) {
        let Some((from, to)) = self.over_and_over else { return };
        if clock - self.over_at < 0.25 { return; }
        self.over_at = clock;
        let next = self.asked_day.map_or(from, |d| d + calendar::DAYS_IN_YEAR);
        let next = if next > to || next < from { from } else { next };
        self.look_at(Some(next));
    }

    /// For what stands on the land: the day that is on show.
    pub fn when(&self) -> When { self.on(self.day()) }
    /// For the sun over it, the sky and the colour of the leaves, which glide from one day on show to the next.
    pub fn light(&self) -> When { self.on(self.today()) }
    fn on(&self, day: Day) -> When {
        // What the player holds by hand he sees at any pace.
        if let Some(season) = self.season { return When { day, season, fields: season, held: true, hour: self.hour.or(self.pace.hour()) }; }
        let south = self.sight.as_ref().is_some_and(|s| s.land.region.middle.lat < 0.0);
        let ([season, fields], held) = self.pace.season(day.of_year() as f32 / calendar::DAYS_IN_YEAR as f32, south);
        When { day, season, fields, held, hour: self.hour.or(self.pace.hour()) }
    }

    /// Lets what is told of the day and the year go on with the pace at which they pass. `wants`: seasons, and night and day.
    pub fn tell_the_time(&mut self, seconds: f32, wants: [bool; 2]) -> bool {
        // In the past a year only has to be fetched. Of the present the clock says how long the last ones took, and it is never less than what was asked for.
        let asked = self.speed.seconds_a_year().unwrap_or(0.0);
        let really = if self.standing.looking_at.is_some() { 0.0 } else { self.standing.seconds_a_year };
        let now = crate::pace::Now { a_year: self.playing().then_some(asked.max(really)), day: self.today().0, wants };
        self.pace.go_on(&now, seconds)
    }

    // ---------------------------------------------------------------- what is chosen

    /// Turns the panel to something and remembers what was there.
    pub fn show(&mut self, side: Option<Side>) {
        if self.side == side { return; }
        self.before.push((self.side, self.choice.clone()));
        if self.before.len() > 60 { self.before.remove(0); }
        self.side = side;
        self.tool = None;
    }
    pub fn go_back(&mut self) {
        if let Some((side, choice)) = self.before.pop() {
            self.side = side;
            self.choice = choice;
            self.tool = None;
            self.turn_maps();
        }
    }

    /// Everything that can be chosen: a place takes the place of the last place, a good of
    /// the last good, and the panel opens on it.
    pub fn choose(&mut self, thing: Thing) {
        let was = self.choice.clone();
        match thing {
            Thing::Region | Thing::State => self.choice.place = None,
            Thing::Good(g) => self.choice.good = Some(g),
            Thing::Idea(i) => self.choice.idea = Some(i),
            Thing::Recipe(r) => {
                let made = self.sight.as_ref().and_then(|s| s.facts.recipes.get(r)?.makes.first().map(|m| m.0));
                if made.is_some() { self.choice.good = made; }
            }
            Thing::Law(_) | Thing::Trade(_) | Thing::Want(_) | Thing::WayKind(_) | Thing::Plant(_) | Thing::Animal(_) => {}
            place => self.choice.place = Some(place),
        }
        let side = Some(match thing { Thing::Region => Side::Page(Page::Towns), Thing::State => Side::Page(Page::Government), thing => Side::Thing(thing) });
        if self.side != side {
            self.before.push((self.side, was));
            if self.before.len() > 60 { self.before.remove(0); }
            self.side = side;
            self.tool = None;
        }
        self.turn_maps();
    }

    pub fn town(&self) -> Option<TownId> { match self.choice.place { Some(Thing::Town(t)) => Some(t), _ => None } }

    /// Where a thing stands, and from how far it is well seen.
    pub fn place_of(&self, thing: Thing) -> Option<(Spot, f64)> {
        let s = self.sight.as_ref()?;
        let site = |id: SiteId| s.land.sites.get(id).map(|x| (x.gate, 900.0));
        let town = |id: TownId| {
            let t = s.board.towns.get(id)?;
            Some((t.middle, (f64::from(t.built_m2 as f32).sqrt() * 4.0).clamp(1800.0, 30_000.0)))
        };
        match thing {
            Thing::Town(t) => town(t),
            Thing::Village(v) => s.board.villages.get(v).map(|v| (v.at, 1800.0)),
            Thing::Tract(t) => s.land.tracts.get(t).map(|t| (t.middle, 3500.0)),
            Thing::Site(x) => site(x),
            Thing::Street(x) => s.land.streets.get(x).and_then(|x| Some((x.line.at(x.line.length_m() / 2.0)?.0, 700.0))),
            Thing::Link(l) => s.ways.links.get(l).and_then(|l| Some((l.line.at(l.length_m / 2.0)?.0, (l.length_m * 1.4).clamp(1500.0, 200_000.0)))),
            Thing::Bed(b) => s.land.beds.get(b).map(|b| (b.edge.middle(), 6000.0)),
            Thing::Heap(h) => s.land.heaps.get(h).map(|h| (h.at, 900.0)),
            Thing::Reach(r) => s.land.reaches.get(r).and_then(|r| Some((r.line.at(r.line.length_m() / 2.0)?.0, 6000.0))),
            Thing::Lake(l) => s.land.lakes.get(l).map(|l| (l.edge.middle(), 9000.0)),
            Thing::Works(w) => {
                let w = s.board.works.get(w)?;
                w.site.and_then(site).or_else(|| town(w.town))
            }
            Thing::Firm(f) => {
                let f = s.board.firms.get(f)?;
                f.works.first().and_then(|w| s.board.works.get(*w)?.site).and_then(site).or_else(|| town(f.home))
            }
            Thing::Project(p) => {
                let p = s.board.projects.get(p)?;
                p.site.and_then(site).or_else(|| town(p.town))
            }
            Thing::Group(g) => town(s.board.groups.get(g)?.town),
            Thing::Bank(b) => town(s.board.banks.get(b)?.town),
            _ => None,
        }
    }

    /// The edits of the history that is played.
    pub fn edits(&self) -> &[board::Edit] { self.game.history(self.standing.played).map_or(&[], |h| &h.edits) }

    /// The histories beside the one on show, for the forks of the timeline: each with the last
    /// day it has in common with that one, and how far it has been lived.
    ///
    /// Either may have parted from the other, or both from a third, and that one from a
    /// fourth. So both are followed back to where they meet.
    pub fn forks(&self) -> Vec<(HistoryId, Day, Day)> {
        let way = |of: HistoryId| {
            let mut way = vec![(of, Day(i32::MAX))];
            // A history comes from an older one, so the way back has an end.
            while let Some((before, day)) = way.last().and_then(|(id, _)| self.game.history(*id)?.from)
                && way.len() <= self.game.histories.len()
            {
                let least = way.last().map_or(day, |w| w.1.min(day));
                way.push((before, least));
            }
            way
        };
        let mine: BTreeMap<HistoryId, Day> = way(self.standing.shown).into_iter().collect();
        let others = self.standing.histories.iter().filter(|h| h.1 != HistoryWhat::Coin && h.0 != self.standing.shown);
        others
            .map(|h| {
                let met = way(h.0).into_iter().find_map(|(id, day)| mine.get(&id).map(|m| day.min(*m)));
                (h.0, met.unwrap_or(self.game.beginning.first_day()).max(self.game.beginning.first_day()).min(h.2), h.2)
            })
            .collect()
    }
}

/// Where the land is cut for whoever looks from here, and how many metres deep: across the middle
/// of the view, from its left hand to its right. With nought for the times it gives as many as fill the face.
pub(crate) fn cut_of(eye: &scene::Eye, times: f32) -> ([Spot; 2], f32, f32) {
    /// As deep as anything is known.
    const KNOWN_M: f64 = 3000.0;
    let long = eye.far * f64::from(eye.shape).max(1.0) * 1.3;
    let (s, c) = f64::from(eye.turn).sin_cos();
    let end = |side: f64| Spot::from_m(eye.at[0] + c * long / 2.0 * side, eye.at[1] - s * long / 2.0 * side);
    // From near, the first hundred metres fill the face; from far, all that can be known.
    let face = (eye.far * 0.35).max(60.0);
    if times <= 0.0 { let deep = face.min(KNOWN_M); return ([end(-1.0), end(1.0)], deep as f32, (face / deep) as f32); }
    ([end(-1.0), end(1.0)], face.min(KNOWN_M * f64::from(times)) as f32 / times.max(0.1), times)
}
