//! The whole mix, played to nobody: the same code that plays in the game, with a list of
//! numbers where the loudspeaker is. For looking at what one cannot listen to.

use crate::Inside;
use base::GoodId;
use kira::backend::{Backend, Renderer};
use kira::{AudioManager, AudioManagerSettings};
use scene::Heard;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::path::Path;

/// Takes the place of a loudspeaker.
pub(crate) struct Paper { renderer: Option<Renderer> }

impl Backend for Paper {
    type Settings = ();
    type Error = Infallible;
    fn setup((): (), _: usize) -> Result<(Paper, u32), Infallible> { Ok((Paper { renderer: None }, Rehearsal::RATE)) }
    fn start(&mut self, renderer: Renderer) -> Result<(), Infallible> {
        self.renderer = Some(renderer);
        Ok(())
    }
}

pub struct Rehearsal { inside: Inside<Paper>, log: Vec<String> }

impl Rehearsal {
    /// Samples a second, for each ear.
    pub const RATE: u32 = 48_000;

    pub fn new(folder: &Path) -> Result<Rehearsal, String> {
        let mut log = Vec::new();
        let Ok(manager) = AudioManager::<Paper>::new(AudioManagerSettings::default());
        Ok(Rehearsal { inside: Inside::open(manager, folder, &mut log)?, log })
    }

    pub fn loud(&mut self, by_kind: &BTreeMap<String, f32>) { self.inside.loud(by_kind); }
    pub fn trades(&mut self, of: BTreeMap<GoodId, String>) { self.inside.trades(of); }
    pub fn behind(&mut self, behind: bool) { self.inside.behind(behind); }
    pub fn play(&mut self, name: &str) { self.inside.strike("screens", &format!("screens/{name}"), 1.0, 0.0); }
    /// The beds that are to be heard now, and how loud, 0 to 1.
    pub fn playing(&self) -> Vec<(String, f32)> { self.inside.playing() }
    /// Bytes of made sound that are held now.
    pub fn bytes(&self) -> usize { self.inside.files.bytes() }
    pub fn told(&mut self) -> Vec<String> { std::mem::take(&mut self.log) }

    /// So many seconds of one view, left and right in turn. What has to be made first is
    /// waited for, so that the same view gives the same numbers.
    pub fn hear(&mut self, heard: &Heard, seconds: f32) -> Vec<f32> {
        const PICTURES: u32 = 30;
        let each = (Rehearsal::RATE / PICTURES) as usize * 2;
        let mut out = Vec::new();
        for _ in 0..(seconds * PICTURES as f32).round() as usize {
            self.inside.hear(heard, 1.0 / PICTURES as f32);
            while self.inside.files.is_waiting() {
                self.inside.take_in(&mut self.log);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            self.inside.take_in(&mut self.log);
            let from = out.len();
            out.resize(from + each, 0.0);
            if let Some(renderer) = &mut self.inside.manager.backend_mut().renderer {
                renderer.on_start_processing();
                renderer.process(&mut out[from..], 2);
            }
        }
        out
    }
}
