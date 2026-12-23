//! Fetches sounds on threads of its own, so that nobody waits for one. A file in the folder
//! wins; where there is none the sound is put together by rules ([`crate::made`]). What is
//! wanted and not yet there is silent, and what cannot be had is said once.

use crate::bed::{Bed, Wave};
use crate::made::{self, Made};
use kira::Frame;
use kira::sound::FromFileError;
use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use kira::sound::streaming::StreamingSoundData;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

pub(crate) type Stream = StreamingSoundData<FromFileError>;

enum Want { Bed(String), Short(String) }

/// What was fetched, and what was wrong on the way. A file that cannot be read is told, and
/// the made sound takes its place.
struct Got { name: String, what: Option<Found>, trouble: Option<String> }

enum Found { Bed(Ground), Short(Takes) }

/// A bed from the disc, read as it plays, or one that was made.
pub(crate) enum Ground { File(Box<Stream>), Made(Arc<Bed>) }

/// The takes of a short sound.
#[derive(Clone)]
pub(crate) enum Takes { Files(Vec<StaticSoundData>), Made(Arc<Vec<Wave>>) }

impl Takes {
    pub fn many(&self) -> usize { match self { Takes::Files(all) => all.len(), Takes::Made(all) => all.len() } }

    /// One of them, ready to be played. A made one is kept in a quarter of the room that
    /// kira wants for it, and is unpacked each time: that is a thousandth of a second.
    pub fn one(&self, n: usize) -> Option<StaticSoundData> {
        match self {
            Takes::Files(all) => all.get(n).cloned(),
            Takes::Made(all) => all.get(n).map(|w| StaticSoundData {
                sample_rate: w.rate,
                frames: w.s.iter().map(|s| Frame::from_mono(*s as f32 / 32767.0)).collect(),
                settings: StaticSoundSettings::default(),
                slice: None,
            }),
        }
    }
}

/// Threads that fetch and make. A view that opens wants some eight beds at once.
const HANDS: usize = 3;
/// Beds that nobody hears any more are kept while all of them fit in so many bytes, for
/// whoever comes back a minute later. Making one again takes a tenth of a second.
const KEPT: usize = 8 << 20;

pub(crate) struct Files {
    /// None when no thread could be started: then there is nobody to ask.
    ask: Option<Sender<Want>>,
    from: Receiver<Got>,
    /// Asked for and not yet come, or known to be missing.
    asked: BTreeSet<String>,
    waiting: usize,
    short: BTreeMap<String, Takes>,
    /// Beds that were made, with the number of the asking at which each was last wanted.
    beds: BTreeMap<String, (Arc<Bed>, u64)>,
    askings: u64,
    /// Those that lie ready and only have to be handed over.
    ready: Vec<(String, Arc<Bed>)>,
}

impl Files {
    pub fn open(folder: &Path, log: &mut Vec<String>) -> Files {
        let (to, from) = channel();
        let (ask, wants) = channel::<Want>();
        let wants = Arc::new(Mutex::new(wants));
        let mut begun = 0;
        for n in 0..HANDS {
            let (folder, wants, to) = (folder.to_path_buf(), wants.clone(), to.clone());
            match std::thread::Builder::new().name(format!("sounds {n}")).spawn(move || fetch(&folder, &wants, &to)) {
                Ok(_) => begun += 1,
                Err(why) => log.push(format!("no thread for the sounds: {why}")),
            }
        }
        Files { ask: (begun > 0).then_some(ask), from, asked: BTreeSet::new(), waiting: 0, short: BTreeMap::new(), beds: BTreeMap::new(), askings: 0, ready: Vec::new() }
    }

    pub fn want_bed(&mut self, name: &str) {
        self.askings += 1;
        if let Some((bed, last)) = self.beds.get_mut(name) {
            *last = self.askings;
            let bed = bed.clone();
            if self.asked.insert(name.to_string()) { self.ready.push((name.to_string(), bed)); }
            return;
        }
        self.want(name, Want::Bed(name.to_string()));
    }

    /// Every take of a short sound, once they are there.
    pub fn short(&mut self, name: &str) -> Option<&Takes> {
        self.want_short(name);
        self.short.get(name)
    }

    /// Says ahead of time that it will be needed.
    pub fn want_short(&mut self, name: &str) { if !self.short.contains_key(name) { self.want(name, Want::Short(name.to_string())); } }

    fn want(&mut self, name: &str, want: Want) {
        let Some(ask) = &self.ask else { return };
        if !self.asked.insert(name.to_string()) { return; }
        if ask.send(want).is_err() { self.ask = None; } else { self.waiting += 1; }
    }

    /// The next bed that has come. Short sounds are put away, and what is missing is told.
    pub fn come(&mut self, log: &mut Vec<String>) -> Option<(String, Ground)> {
        if let Some((name, bed)) = self.ready.pop() {
            self.asked.remove(&name);
            return Some((name, Ground::Made(bed)));
        }
        loop {
            let got = self.from.try_recv().ok()?;
            self.waiting -= 1;
            let name = got.name;
            if let Some(why) = got.trouble { log.push(format!("sound {name}: {why}")); }
            match got.what {
                None => {}
                Some(Found::Bed(ground)) => {
                    // It can be asked for again after it was put away.
                    self.asked.remove(&name);
                    if let Ground::Made(bed) = &ground {
                        self.beds.insert(name.clone(), (bed.clone(), self.askings));
                        self.make_room();
                    }
                    return Some((name, ground));
                }
                Some(Found::Short(takes)) => { self.short.insert(name, takes); }
            }
        }
    }

    /// Those that play are held by whoever plays them, so only the silent ones go.
    fn make_room(&mut self) {
        while self.beds.values().map(|b| b.0.bytes()).sum::<usize>() > KEPT {
            let Some(oldest) = self.beds.iter().filter(|b| Arc::strong_count(&b.1.0) == 1).min_by_key(|b| b.1.1).map(|b| b.0.clone()) else { return };
            self.beds.remove(&oldest);
        }
    }

    /// Bytes of all made sounds that are held now.
    pub fn bytes(&self) -> usize {
        let short = self.short.values().map(|t| match t { Takes::Files(_) => 0, Takes::Made(all) => all.iter().map(Wave::bytes).sum::<usize>() }).sum::<usize>();
        short + self.beds.values().map(|b| b.0.bytes()).sum::<usize>()
    }

    /// Is something asked for that has not come?
    pub fn is_waiting(&self) -> bool { self.ask.is_some() && self.waiting > 0 }

    /// A file that broke off while it played is not asked for again.
    pub fn give_up(&mut self, name: &str) { self.asked.insert(name.to_string()); }
}

fn fetch(folder: &Path, wants: &Mutex<Receiver<Want>>, to: &Sender<Got>) {
    // Ends by itself when nobody asks any more.
    loop {
        let want = wants.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let got = match want {
            Err(_) => return,
            Ok(Want::Bed(name)) => bed(folder, name),
            Ok(Want::Short(name)) => short(folder, name),
        };
        if to.send(got).is_err() { return; }
    }
}

fn bed(folder: &Path, name: String) -> Got {
    let mut trouble = None;
    if let Some(path) = takes(folder, &name).into_iter().next() {
        match Stream::from_file(&path) {
            Ok(data) => return Got { name, what: Some(Found::Bed(Ground::File(Box::new(data)))), trouble },
            Err(why) => trouble = Some(format!("{} cannot be read: {why}", path.display())),
        }
    }
    let what = if let Some(Made::Bed(bed)) = made::make(&name) { Some(Found::Bed(Ground::Made(bed))) } else { None };
    if what.is_none() { trouble.get_or_insert_with(|| NOBODY.to_string()); }
    Got { name, what, trouble }
}

fn short(folder: &Path, name: String) -> Got {
    let mut trouble = None;
    let mut read = Vec::new();
    for path in takes(folder, &name) {
        match StaticSoundData::from_file(&path) {
            Ok(data) => read.push(data),
            Err(why) => trouble = Some(format!("{} cannot be read: {why}", path.display())),
        }
    }
    let what = if !read.is_empty() { Some(Found::Short(Takes::Files(read))) } else if let Some(Made::Short(takes)) = made::make(&name) { Some(Found::Short(Takes::Made(takes))) } else { None };
    if what.is_none() { trouble.get_or_insert_with(|| NOBODY.to_string()); }
    Got { name, what, trouble }
}

const NOBODY: &str = "there is no file, and nobody has written how it is made";

/// `name.ogg`, or `name_1.ogg`, `name_2.ogg` and so on.
fn takes(folder: &Path, name: &str) -> Vec<PathBuf> {
    const ENDINGS: [&str; 4] = ["ogg", "flac", "wav", "mp3"];
    let there = |name: &str| ENDINGS.iter().map(|e| folder.join(format!("{name}.{e}"))).find(|p| p.is_file());
    let mut all: Vec<PathBuf> = there(name).into_iter().collect();
    all.extend((1..).map_while(|n| there(&format!("{name}_{n}"))));
    all
}
