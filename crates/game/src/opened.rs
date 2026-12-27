//! A kept game opened to be read and not to be played: its states one by one, and all that its
//! record holds. No thread is begun and nothing is written into its folder.

use crate::cellar::{self, Cellar};
use crate::pieces::What;
use crate::{Game, HistoryId};
use base::keep::Unreadable;
use base::*;
use record::Record;
use std::path::Path;
use std::sync::Arc;
use world::World;

pub struct Opened {
    pub game: Game,
    pub played: HistoryId,
    cellar: Arc<Cellar>,
}

impl Opened {
    pub fn open(folder: &Path) -> Result<Opened, Unreadable> {
        let (game, sheet, _) = cellar::read(folder)?;
        let (cellar, _) = Cellar::open(folder.to_path_buf());
        Ok(Opened { game, played: sheet.played, cellar })
    }

    /// The evening of every kept state of the history that was played, the oldest first, and whether it is
    /// one in which the game was left.
    pub fn states(&self) -> Vec<(Day, bool)> {
        let mut days: Vec<(Day, bool)> = self.cellar.labels().iter().filter(|l| l.what != What::Record && l.history == self.played).map(|l| (l.lived, l.what == What::Left)).collect();
        days.sort_unstable();
        days
    }

    /// The world on the evening of a day of which the state is kept.
    pub fn world(&self, day: Day) -> Result<World, Unreadable> {
        let label = self.cellar.labels().into_iter().find(|l| l.what != What::Record && l.history == self.played && l.lived == day);
        self.cellar.world(&label.ok_or_else(|| Unreadable(format!("no state of day {} is kept", day.0)))?)
    }

    pub fn record(&self) -> Option<Arc<Record>> { self.cellar.told(self.played).map(|t| t.record) }
}
