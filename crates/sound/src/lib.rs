//! What is in view is heard (design page 16, "Sound").
//!
//! Knows: how a sound is put together by rules, how to mix a bed and how to drop events on
//! it. Does not know: why a train passes.
//!
//! **Every sound is made** when it is first wanted, by rules, on threads of its own, and
//! comes out the same each time: [`made`] has a recipe for every name. No recording is used
//! and no sound generator. **A file wins over a made sound,** should one come later: one
//! folder for each kind, one file for each name, and `name_1`, `name_2`, ... where there are
//! several takes: `nature/wind.ogg`, `events/hammer_1.ogg`. Ogg, flac, wav or mp3.
//! [`every_file`] lists the names.
//!
//! **Beds** have no end and never come round to their beginning ([`bed`]); only their
//! loudness changes. **Events** are short and come at measured intervals: the more there is
//! of a thing, the shorter the interval, up to what one can bear.
//!
//! Whoever cannot hear judges by figures and pictures: [`judge`], and `iso-run sounds`. A
//! [`Rehearsal`] is the whole mix played to nobody.

pub mod bed;
mod events;
mod files;
pub mod judge;
pub mod made;
mod mix;
mod rehearsal;
mod tape;

pub use rehearsal::Rehearsal;

use base::{Chance, GoodId};
use bed::{Dial, Laid};
use events::{Events, View};
use files::{Files, Ground};
use kira::backend::Backend;
use kira::sound::FromFileError;
use kira::sound::streaming::StreamingSoundHandle;
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Easing, Panning, PlaybackRate, Tween};
use mix::Mixer;
use scene::Heard;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

/// The kinds of sound that have a loudness of their own. In the settings each stands under
/// this name, from 0 to 1; one that is not there is at its full, and `all` goes over
/// everything. The words are `sound.<kind>`.
pub const KINDS: [&str; 5] = ["nature", "town", "works", "events", "screens"];
/// The one that goes over all the others.
pub const ALL: &str = "all";

/// Beds are mixed so many times a second. Oftener is not heard, and each time costs.
const MIXED_EVERY: f32 = 0.1;
/// How long a bed takes to reach a new loudness.
const GLIDE: Duration = Duration::from_millis(900);
/// A bed nobody has heard for so many seconds is put away.
const PUT_AWAY: f32 = 12.0;
/// While the years fly by there is news every second. So many seconds lie between two that
/// are heard; all of them can be read.
const NEWS_APART: f32 = 7.0;
/// Quieter than this, against the loudest, is nothing: it is not worth a thread or a byte.
const NOTHING: f32 = 0.02;

pub struct Sound { inside: Option<Box<Inside<DefaultBackend>>>, log: Vec<String> }

/// Everything behind the door. `B` is what the sound goes out through: a loudspeaker, or in a
/// rehearsal a list of numbers.
pub(crate) struct Inside<B: Backend> {
    /// Held so that the loudspeaker stays open. Dropping it ends every sound.
    pub manager: AudioManager<B>,
    tracks: BTreeMap<&'static str, TrackHandle>,
    pub files: Files,
    beds: BTreeMap<String, Bed>,
    events: Events,
    mixer: Mixer,
    trades: BTreeMap<GoodId, String>,
    behind: bool,
    since_mixed: f32,
    since_news: f32,
    /// Counts what was drawn by lot, so that no two hammers sound alike.
    drawn: i64,
    /// Said once.
    strange: Vec<String>,
}

struct Bed {
    hand: Hand,
    /// As loud as it is on its way to be, and for how long it has been silent.
    at: f32,
    silent: f32,
}

/// What a bed is held by while it plays.
enum Hand { File(StreamingSoundHandle<FromFileError>), Made(Arc<Dial>) }

impl Hand {
    fn turn(&mut self, level: f32) {
        match self {
            Hand::File(handle) => handle.set_volume(decibels(level), glide(GLIDE)),
            // It glides by itself.
            Hand::Made(dial) => dial.turn(level),
        }
    }
    fn end(&mut self) {
        match self {
            Hand::File(handle) => handle.stop(glide(Duration::from_millis(50))),
            Hand::Made(dial) => dial.end(),
        }
    }
}

impl Sound {
    /// Silent, and no fault, on a computer without a loudspeaker.
    pub fn new(folder: &std::path::Path) -> Sound {
        let mut log = Vec::new();
        let inside = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).map_err(|e| e.to_string()).and_then(|manager| Inside::open(manager, folder, &mut log));
        let inside = match inside {
            Ok(inside) => Some(Box::new(inside)),
            Err(why) => {
                log.push(format!("no loudspeaker: {why}"));
                None
            }
        };
        Sound { inside, log }
    }

    pub fn loud(&mut self, by_kind: &BTreeMap<String, f32>) {
        let Some(inside) = &mut self.inside else { return };
        inside.loud(by_kind);
        for strange in by_kind.keys().filter(|k| *k != ALL && !KINDS.contains(&k.as_str())) {
            let line = format!("the settings speak of a kind of sound that nothing has: {strange}");
            if !inside.strange.contains(&line) {
                self.log.push(line.clone());
                inside.strange.push(line);
            }
        }
    }

    /// Which sound a works has, by what it makes: "metal", "cloth", "wood". A good that is
    /// not in the list has the sound of works in general, and "service" has none. This part
    /// does not know the goods, so somebody has to say it once.
    pub fn trades(&mut self, of: BTreeMap<GoodId, String>) {
        if let Some(inside) = &mut self.inside { inside.trades = of; }
    }

    /// Nobody listens to a window that lies behind another. Everything fades, and is where
    /// it was when the window comes to the front again.
    pub fn behind(&mut self, behind: bool) {
        if let Some(inside) = &mut self.inside { inside.behind(behind); }
    }

    pub fn hear(&mut self, heard: &Heard, seconds: f32) {
        let Some(inside) = &mut self.inside else { return };
        inside.take_in(&mut self.log);
        if !inside.behind { inside.hear(heard, seconds.clamp(0.0, 1.0)); }
    }

    /// A click, a card opening, good news: one of [`PANELS`]. News that follows on other
    /// news within some seconds is not heard.
    pub fn play(&mut self, name: &str) {
        let Some(inside) = &mut self.inside else { return };
        inside.take_in(&mut self.log);
        inside.play(name);
    }

    /// What could not be heard and why, each thing said once. Whoever keeps the log asks.
    pub fn told(&mut self) -> Vec<String> { std::mem::take(&mut self.log) }
}

/// What a panel can say, by the names [`Sound::play`] takes.
pub const PANELS: [&str; 5] = ["click", "open", "close", "good_news", "bad_news"];

/// Every sound the game can use, without an ending. Each of them can be made, and each can
/// be recorded instead.
pub fn every_file() -> Vec<String> {
    let mut all = mix::names();
    all.extend(events::names());
    all.extend(PANELS.map(|n| format!("screens/{n}")));
    all
}

impl<B: Backend> Inside<B> {
    pub fn open(mut manager: AudioManager<B>, folder: &std::path::Path, log: &mut Vec<String>) -> Result<Inside<B>, String> {
        let mut tracks = BTreeMap::new();
        for kind in KINDS {
            tracks.insert(kind, manager.add_sub_track(TrackBuilder::new()).map_err(|e| e.to_string())?);
        }
        let mut files = Files::open(folder, log);
        // The first click is to be heard, and not only the second.
        for name in PANELS { files.want_short(&format!("screens/{name}")); }
        Ok(Inside {
            manager,
            tracks,
            files,
            beds: BTreeMap::new(),
            events: Events::default(),
            mixer: Mixer::default(),
            trades: BTreeMap::new(),
            behind: false,
            since_mixed: MIXED_EVERY,
            since_news: NEWS_APART,
            drawn: 0,
            strange: Vec::new(),
        })
    }

    pub fn loud(&mut self, by_kind: &BTreeMap<String, f32>) {
        let of = |kind: &str| by_kind.get(kind).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        for (kind, track) in &mut self.tracks {
            track.set_volume(decibels(ear(of(kind))), glide(Duration::from_millis(150)));
        }
        self.manager.main_track().set_volume(decibels(ear(of(ALL))), glide(Duration::from_millis(150)));
    }

    pub fn trades(&mut self, of: BTreeMap<GoodId, String>) { self.trades = of; }

    pub fn behind(&mut self, behind: bool) {
        if self.behind == behind { return; }
        self.behind = behind;
        for track in self.tracks.values_mut() {
            if behind { track.pause(glide(Duration::from_millis(400))) } else { track.resume(glide(Duration::from_millis(700))) }
        }
    }

    /// Whatever has been fetched or made since the last time.
    pub fn take_in(&mut self, log: &mut Vec<String>) {
        while let Some((name, ground)) = self.files.come(log) {
            let Some(track) = kind_of(&name).and_then(|kind| self.tracks.get_mut(kind)) else { continue };
            // Each begins somewhere else, so that a town does not sound the same each time
            // one comes to it.
            let lot = lots().why("begins").nth(self.drawn);
            self.drawn += 1;
            let hand = match ground {
                Ground::File(data) => {
                    let from = lot.unit() * data.duration().as_secs_f64();
                    track.play(data.loop_region(0.0..).start_position(from).volume(Decibels::SILENCE)).map(Hand::File).map_err(|e| e.to_string())
                }
                Ground::Made(bed) => track.play(Laid { bed, luck: lot }).map(Hand::Made).map_err(|e| e.to_string()),
            };
            match hand {
                Ok(hand) => { self.beds.insert(name, Bed { hand, at: 0.0, silent: 0.0 }); }
                Err(why) => log.push(format!("{name} cannot be played: {why}")),
            }
        }
        // One that broke off is tried again when it is next wanted, unless the file is bad.
        let mut broken = Vec::new();
        for (name, bed) in &mut self.beds {
            if let Hand::File(handle) = &mut bed.hand && let Some(why) = handle.pop_error() {
                log.push(format!("{name} broke off: {why}"));
                broken.push(name.clone());
            }
        }
        for name in broken {
            self.beds.remove(&name);
            self.files.give_up(&name);
        }
    }

    pub fn hear(&mut self, heard: &Heard, seconds: f32) {
        self.since_news += seconds;
        if self.behind { return; }
        let quarries = heard.works.iter().filter(|w| self.trades.get(&w.0).is_some_and(|t| t == mix::QUARRY)).map(|w| w.1).sum::<f32>().clamp(0.0, 1.0);
        let view = View { heard, quarries };
        for event in self.events.due(&view, seconds) {
            self.strike("events", &format!("events/{}", event.name), event.loud, event.aside);
        }
        self.since_mixed += seconds;
        if self.since_mixed < MIXED_EVERY { return; }
        let since = std::mem::take(&mut self.since_mixed);
        for name in self.events.soon(&view) { self.files.want_short(&format!("events/{name}")); }
        let mixed = self.mixer.beds(heard, &self.trades, since);

        for (name, level) in &mixed {
            if *level > NOTHING && !self.beds.contains_key(name) { self.files.want_bed(name); }
        }
        let mut away = Vec::new();
        for (name, bed) in &mut self.beds {
            let level = mixed.get(name).copied().filter(|l| *l > NOTHING).unwrap_or(0.0);
            // A change too small to hear is not worth a word to the loudspeaker.
            if (level - bed.at).abs() > 0.01 || (level == 0.0 && bed.at != 0.0) {
                bed.hand.turn(level);
                bed.at = level;
            }
            bed.silent = if level == 0.0 { bed.silent + since } else { 0.0 };
            if bed.silent > PUT_AWAY { away.push(name.clone()); }
        }
        for name in away {
            if let Some(mut bed) = self.beds.remove(&name) { bed.hand.end(); }
        }
    }

    pub fn play(&mut self, name: &str) {
        if name.ends_with("_news") {
            if self.since_news < NEWS_APART { return; }
            self.since_news = 0.0;
        }
        self.strike("screens", &format!("screens/{name}"), 1.0, 0.0);
    }

    /// Plays a short sound once, never twice quite alike.
    pub fn strike(&mut self, kind: &str, name: &str, loud: f32, aside: f32) {
        if self.behind || loud <= NOTHING { return; }
        let lots = [self.events.lot(self.drawn), self.events.lot(self.drawn + 1)];
        self.drawn += 2;
        let Some(takes) = self.files.short(name) else { return };
        let Some(data) = takes.one((lots[0] * takes.many() as f32) as usize) else { return };
        let mut data = data.volume(decibels(loud)).panning(Panning(aside.clamp(-0.8, 0.8)));
        if kind != "screens" { data = data.playback_rate(PlaybackRate(0.96 + 0.08 * f64::from(lots[1]))); }
        if let Some(track) = self.tracks.get_mut(kind) {
            // Too many at once is no loss: there is enough to hear.
            let _ = track.play(data);
        }
    }

    /// The beds that are to be heard now and how loud each is on its way to be.
    pub fn playing(&self) -> Vec<(String, f32)> { self.beds.iter().filter(|b| b.1.at > 0.0).map(|(n, b)| (n.clone(), b.at)).collect() }
}

/// The folder a file lies in is its kind.
fn kind_of(name: &str) -> Option<&'static str> {
    let folder = name.split('/').next()?;
    KINDS.into_iter().find(|k| *k == folder)
}

/// A loudness from 0 to 1 as the ear takes it: half way down a slider sounds half as loud,
/// which is about a third of the swing of the air.
fn ear(level: f32) -> f32 { level.powf(1.7) }

fn decibels(swing: f32) -> Decibels {
    if swing <= 0.001 { Decibels::SILENCE } else { Decibels((20.0 * swing.log10()).max(Decibels::SILENCE.0)) }
}

fn glide(duration: Duration) -> Tween { Tween { duration, easing: Easing::Linear, ..Default::default() } }

/// Luck for sounds only; it touches nothing in the world.
pub(crate) fn lots() -> Chance { Chance::new(0x50_4e_44) }
