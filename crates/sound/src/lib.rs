//! What is in view is heard (design page 16, "Sound").
//!
//! Knows: how to mix a bed and drop events on it. Does not know: why a train passes.
//! The recorded sounds come later with the other assets; a sound that is missing is
//! silent and says so once in the log.
//!
//! **The files.** One folder for each kind of sound, one file for each name, and
//! `name_1`, `name_2`, … where there are several of a thing: `nature/wind.ogg`,
//! `events/hammer_1.ogg`. Ogg, flac, wav or mp3. The names are in [`mix`] and [`events`],
//! and [`every_file`] lists them for whoever records.
//!
//! **Beds** go round without an end and only their loudness changes. They are read from
//! disc as they play. **Events** are short, are kept in memory, and come at measured
//! intervals: the more there is of a thing, the shorter the interval.

mod events;
mod files;
mod mix;

use base::{Chance, GoodId};
use events::Events;
use files::{Files, Got};
use kira::sound::FromFileError;
use kira::sound::streaming::StreamingSoundHandle;
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Easing, Panning, PlaybackRate, Tween};
use scene::Heard;
use std::collections::BTreeMap;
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
/// Quieter than this is nothing.
const NOTHING: f32 = 0.004;

pub struct Sound { pub(crate) inside: Option<Box<Inside>>, log: Vec<String> }

pub(crate) struct Inside {
    /// Held so that the loudspeaker stays open. Dropping it ends every sound.
    manager: AudioManager<DefaultBackend>,
    tracks: BTreeMap<&'static str, TrackHandle>,
    files: Files,
    beds: BTreeMap<String, Bed>,
    events: Events,
    trades: BTreeMap<GoodId, String>,
    behind: bool,
    since_mixed: f32,
    /// Counts what was drawn by lot, so that no two hammers sound alike.
    drawn: i64,
    /// Said once.
    strange: Vec<String>,
}

struct Bed {
    handle: StreamingSoundHandle<FromFileError>,
    /// As loud as it is on its way to be, and for how long it has been silent.
    at: f32,
    silent: f32,
}

impl Sound {
    /// Silent, and no fault, on a computer without a loudspeaker.
    pub fn new(folder: &std::path::Path) -> Sound {
        let mut log = Vec::new();
        let inside = match Inside::open(folder, &mut log) {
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
        let of = |kind: &str| by_kind.get(kind).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        for (kind, track) in &mut inside.tracks {
            track.set_volume(decibels(ear(of(kind))), glide(Duration::from_millis(150)));
        }
        inside.manager.main_track().set_volume(decibels(ear(of(ALL))), glide(Duration::from_millis(150)));
        for strange in by_kind.keys().filter(|k| *k != ALL && !KINDS.contains(&k.as_str())) {
            let line = format!("the settings speak of a kind of sound that nothing has: {strange}");
            if !inside.strange.contains(&line) {
                self.log.push(line.clone());
                inside.strange.push(line);
            }
        }
    }

    /// Which sound a works has, by what it makes: "metal", "cloth", "wood". A good that is
    /// not in the list has the sound of works in general. This part does not know the
    /// goods, so somebody has to say it once.
    pub fn trades(&mut self, of: BTreeMap<GoodId, String>) {
        if let Some(inside) = &mut self.inside { inside.trades = of; }
    }

    /// Nobody listens to a window that lies behind another. Everything fades, and is where
    /// it was when the window comes to the front again.
    pub fn behind(&mut self, behind: bool) {
        let Some(inside) = &mut self.inside else { return };
        if inside.behind == behind { return; }
        inside.behind = behind;
        for track in inside.tracks.values_mut() {
            if behind { track.pause(glide(Duration::from_millis(400))) } else { track.resume(glide(Duration::from_millis(700))) }
        }
    }

    pub fn hear(&mut self, heard: &Heard, seconds: f32) {
        let Some(inside) = &mut self.inside else { return };
        inside.take_in(&mut self.log);
        if !inside.behind { inside.hear(heard, seconds.clamp(0.0, 1.0)); }
    }

    /// A click, a card opening, good news.
    pub fn play(&mut self, name: &str) {
        let Some(inside) = &mut self.inside else { return };
        inside.take_in(&mut self.log);
        inside.strike("screens", &format!("screens/{name}"), 1.0, 0.0);
    }

    /// What could not be heard and why, each thing said once. Whoever keeps the log asks.
    pub fn told(&mut self) -> Vec<String> { std::mem::take(&mut self.log) }
}

/// Every file that can be used, without its ending: the list to record from.
pub fn every_file() -> Vec<String> {
    let mut all = mix::names();
    all.extend(events::names());
    all.extend(["click", "open", "close", "good_news", "bad_news"].map(|n| format!("screens/{n}")));
    all
}

impl Inside {
    fn open(folder: &std::path::Path, log: &mut Vec<String>) -> Result<Inside, String> {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).map_err(|e| e.to_string())?;
        let mut tracks = BTreeMap::new();
        for kind in KINDS {
            tracks.insert(kind, manager.add_sub_track(TrackBuilder::new()).map_err(|e| e.to_string())?);
        }
        Ok(Inside {
            manager,
            tracks,
            files: Files::open(folder, log),
            beds: BTreeMap::new(),
            events: Events::default(),
            trades: BTreeMap::new(),
            behind: false,
            since_mixed: MIXED_EVERY,
            drawn: 0,
            strange: Vec::new(),
        })
    }

    /// Whatever the disc has given since the last time.
    fn take_in(&mut self, log: &mut Vec<String>) {
        while let Some(got) = self.files.come(log) {
            let Got::Bed(name, data) = got else { continue };
            let Some(track) = kind_of(&name).and_then(|kind| self.tracks.get_mut(kind)) else { continue };
            // Each begins somewhere else, so that a town does not sound the same each time
            // one comes to it.
            let long = data.duration().as_secs_f64();
            let from = f64::from(self.events.lot(self.drawn)) * long;
            self.drawn += 1;
            match track.play(data.loop_region(0.0..).start_position(from).volume(Decibels::SILENCE)) {
                Ok(handle) => { self.beds.insert(name, Bed { handle, at: 0.0, silent: 0.0 }); }
                Err(why) => log.push(format!("{name} cannot be played: {why}")),
            }
        }
        // One that broke off is tried again when it is next wanted, unless the file is bad.
        let mut broken = Vec::new();
        for (name, bed) in &mut self.beds {
            if let Some(why) = bed.handle.pop_error() {
                log.push(format!("{name} broke off: {why}"));
                broken.push(name.clone());
            }
        }
        for name in broken {
            self.beds.remove(&name);
            self.files.give_up(&name);
        }
    }

    fn hear(&mut self, heard: &Heard, seconds: f32) {
        for event in self.events.due(heard, seconds) {
            self.strike("events", &format!("events/{}", event.name), event.loud, event.aside);
        }
        self.since_mixed += seconds;
        if self.since_mixed < MIXED_EVERY { return; }
        let since = std::mem::take(&mut self.since_mixed);
        let mixed = mix::beds(heard, &self.trades);

        for (name, level) in &mixed {
            if *level > NOTHING && !self.beds.contains_key(name) { self.files.want_bed(name); }
        }
        let mut away = Vec::new();
        for (name, bed) in &mut self.beds {
            let level = mixed.get(name).copied().filter(|l| *l > NOTHING).unwrap_or(0.0);
            // A change too small to hear is not worth a word to the loudspeaker.
            if (level - bed.at).abs() > 0.01 || (level == 0.0 && bed.at != 0.0) {
                bed.handle.set_volume(decibels(level), glide(GLIDE));
                bed.at = level;
            }
            bed.silent = if level == 0.0 { bed.silent + since } else { 0.0 };
            if bed.silent > PUT_AWAY { away.push(name.clone()); }
        }
        for name in away {
            if let Some(mut bed) = self.beds.remove(&name) { bed.handle.stop(glide(Duration::from_millis(50))); }
        }
    }

    /// Plays a short sound once, never twice quite alike.
    fn strike(&mut self, kind: &str, name: &str, loud: f32, aside: f32) {
        if self.behind || loud <= NOTHING { return; }
        let lots = [self.events.lot(self.drawn), self.events.lot(self.drawn + 1)];
        self.drawn += 2;
        let Some(takes) = self.files.short(name) else { return };
        let Some(data) = takes.get((lots[0] * takes.len() as f32) as usize) else { return };
        let mut data = data.volume(decibels(loud)).panning(Panning(aside.clamp(-0.8, 0.8)));
        if kind != "screens" { data = data.playback_rate(PlaybackRate(0.95 + 0.1 * f64::from(lots[1]))); }
        if let Some(track) = self.tracks.get_mut(kind) {
            // Too many at once is no loss: there is enough to hear.
            let _ = track.play(data);
        }
    }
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
