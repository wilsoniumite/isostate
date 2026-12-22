//! Fetches sounds from disc on a thread of its own, so that nobody waits for one. What is
//! wanted and not yet there is silent; what is not on the disc is said once.

use kira::sound::FromFileError;
use kira::sound::static_sound::StaticSoundData;
use kira::sound::streaming::StreamingSoundData;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

pub(crate) type Stream = StreamingSoundData<FromFileError>;

enum Want { Bed(String), Short(String) }

pub(crate) enum Got { Bed(String, Box<Stream>), Short(String, Vec<StaticSoundData>), Bad(String, String) }

pub(crate) struct Files {
    /// Without a folder there is nobody to ask.
    ask: Option<Sender<Want>>,
    from: Receiver<Got>,
    /// Asked for and not yet come, or known to be missing.
    asked: BTreeSet<String>,
    short: BTreeMap<String, Vec<StaticSoundData>>,
}

const ENDINGS: [&str; 4] = ["ogg", "flac", "wav", "mp3"];

impl Files {
    pub fn open(folder: &Path, log: &mut Vec<String>) -> Files {
        let (to, from) = channel();
        let (ask, wants) = channel::<Want>();
        let folder = folder.to_path_buf();
        let there = folder.is_dir();
        if !there {
            // Said once for all of them, and not forty times.
            log.push(format!("there are no sounds in {}: the game is silent", folder.display()));
        }
        let ask = there
            .then(|| std::thread::Builder::new().name("sounds".to_string()).spawn(move || fetch(&folder, &wants, &to)).ok())
            .flatten()
            .map(|_| ask);
        Files { ask, from, asked: BTreeSet::new(), short: BTreeMap::new() }
    }

    pub fn want_bed(&mut self, name: &str) { self.want(name, Want::Bed(name.to_string())); }

    /// Every take of a short sound, once they are there.
    pub fn short(&mut self, name: &str) -> Option<&[StaticSoundData]> {
        if !self.short.contains_key(name) { self.want(name, Want::Short(name.to_string())); }
        self.short.get(name).map(Vec::as_slice)
    }

    fn want(&mut self, name: &str, want: Want) {
        let Some(ask) = &self.ask else { return };
        if self.asked.insert(name.to_string()) && ask.send(want).is_err() { self.ask = None; }
    }

    /// The next bed that has come. Short sounds are put away, and what is missing is told.
    pub fn come(&mut self, log: &mut Vec<String>) -> Option<Got> {
        loop {
            match self.from.try_recv().ok()? {
                Got::Bed(name, data) => {
                    // It can be asked for again after it was put away.
                    self.asked.remove(&name);
                    return Some(Got::Bed(name, data));
                }
                Got::Short(name, takes) => { self.short.insert(name, takes); }
                Got::Bad(name, why) => log.push(format!("no sound for {name}: {why}")),
            }
        }
    }

    /// A file that broke off while it played is not asked for again.
    pub fn give_up(&mut self, name: &str) { self.asked.insert(name.to_string()); }
}

fn fetch(folder: &Path, wants: &Receiver<Want>, to: &Sender<Got>) {
    // Ends by itself when nobody asks any more.
    while let Ok(want) = wants.recv() {
        let got = match want {
            Want::Bed(name) => match takes(folder, &name).into_iter().next() {
                None => Got::Bad(name, "there is no such file".to_string()),
                Some(path) => match Stream::from_file(&path) {
                    Ok(data) => Got::Bed(name, Box::new(data)),
                    Err(why) => Got::Bad(name, why.to_string()),
                },
            },
            Want::Short(name) => {
                let mut why = "there is no such file".to_string();
                let mut read = Vec::new();
                for path in takes(folder, &name) {
                    match StaticSoundData::from_file(&path) {
                        Ok(data) => read.push(data),
                        Err(e) => why = e.to_string(),
                    }
                }
                if read.is_empty() { Got::Bad(name, why) } else { Got::Short(name, read) }
            }
        };
        if to.send(got).is_err() { return; }
    }
}

/// `name.ogg`, or `name_1.ogg`, `name_2.ogg` and so on.
fn takes(folder: &Path, name: &str) -> Vec<PathBuf> {
    let there = |name: &str| ENDINGS.iter().map(|e| folder.join(format!("{name}.{e}"))).find(|p| p.is_file());
    let mut all: Vec<PathBuf> = there(name).into_iter().collect();
    all.extend((1..).map_while(|n| there(&format!("{name}_{n}"))));
    all
}
