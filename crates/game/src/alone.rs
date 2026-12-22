//! Running a game with nobody looking: no threads of its own, no pace, nothing on disc.

use crate::line::sight_of;
use crate::{Game, course};
use base::*;
use record::{Record, Sight};
use world::{Stopped, Waiting, World};

struct Nobody;
impl Waiting for Nobody {
    fn stage(&self, _: Said, _: f32) {}
}

pub(crate) fn run(game: &Game, to: Day, each_month: &mut dyn FnMut(&Sight)) -> Result<Record, Stopped> {
    let mut world = World::begin(&game.planet, &game.region, game.facts.clone(), &game.beginning, game.givens.clone(), &Nobody)?;
    let history = course::last_played(game);
    let mut record = Record::default();
    while world.today() < to {
        let day = world.today() + 1;
        let edits = history.map(|h| h.on(day)).unwrap_or_default();
        let paper = world.day(&edits)?;
        if !edits.is_empty() { record.edited(day); }
        if !paper.happenings.is_empty() { record.tell(paper.happenings); }
        if paper.month_end {
            let sight = sight_of(&world, day);
            record.take(&sight);
            each_month(&sight);
        }
    }
    Ok(record)
}
