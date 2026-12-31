//! What a list of edits means: which of them are done on a day, and by what name the state
//! of a history on a day is known.

use crate::inside::Inside;
use crate::{Game, History, HistoryId, HistoryWhat};
use base::keep::{fingerprint, to_bytes};
use base::*;
use board::{Edit, EditWhat};

impl History {
    /// The edits to be done on a day, in the order in which they were made.
    pub(crate) fn on(&self, day: Day) -> Vec<Edit> { self.edits.iter().filter(|e| !e.off && e.day == day).cloned().collect() }

    /// The edits in force up to a day, in the order in which they are done.
    pub(crate) fn done(&self, until: Day) -> Vec<(Day, &EditWhat)> {
        let mut done: Vec<(Day, &EditWhat)> = self.edits.iter().filter(|e| !e.off && e.day <= until).map(|e| (e.day, &e.what)).collect();
        done.sort_by_key(|e| e.0);
        done
    }

    /// What a state of this history is known by when a day has been lived: a number for the
    /// beginning and every edit done until then. Two histories with the same number have
    /// lived the same days, whatever they are called.
    pub(crate) fn course(&self, root: u64, lived: Day) -> u64 { fingerprint(&to_bytes(&(root, self.done(lived)))) }

    /// Do two histories have the same edits in force, on all days?
    pub(crate) fn same_as(&self, other: &History) -> bool { self.done(Day(i32::MAX)) == other.done(Day(i32::MAX)) }

    /// A history that shares this one's days up to and with `last`, and nothing after it.
    pub(crate) fn part(&self, id: HistoryId, last: Day, what: HistoryWhat) -> History {
        let mut edits = self.edits.clone();
        for e in &mut edits { e.off |= e.day > last; }
        History { id, from: Some((self.id, last)), edits, what }
    }

    /// Switches off everything that was changed since a day.
    pub(crate) fn without_since(&self, id: HistoryId, since: Day) -> History { self.part(id, since - 1, HistoryWhat::Without) }

    /// The same region with one coin moved on a day. `nth` says which purses it is.
    pub(crate) fn with_a_coin(&self, id: HistoryId, since: Day, nth: u32, seed: u64) -> History {
        let luck = Chance::new(seed).why("one coin moved").nth(nth as i64).draw();
        let mut h = self.part(id, since - 1, HistoryWhat::Coin);
        h.edits.push(Edit { day: since, what: EditWhat::OneCoin { luck }, off: false });
        h
    }
}

/// The played history once its last edit in force is taken back.
pub(crate) struct Without {
    pub now: History,
    /// The day that edit was made on.
    pub day: Day,
    /// It was the edit this history began with, so there is nothing left of it: the one it
    /// came from is taken up again, as of the last day they had in common.
    pub back_to: Option<(HistoryId, Day)>,
}

/// None if there is no edit to take back.
pub(crate) fn without_the_last(inside: &Inside) -> Option<Without> {
    let mut now = inside.history(inside.played())?;
    let at = now.edits.iter().rposition(|e| !e.off)?;
    let day = now.edits.remove(at).day;
    let nothing_left = |from: HistoryId, last: Day| {
        day == last + 1 && inside.history(from).is_some_and(|old| old.what == HistoryWhat::Played && now.same_as(&old.part(now.id, last, HistoryWhat::Played)))
    };
    let back_to = now.from.filter(|(from, last)| nothing_left(*from, *last));
    Some(Without { now, day, back_to })
}

/// A number for all that a game begins with, apart from the planet's own points, of which
/// the folder of the game holds one copy only.
pub(crate) fn root_of(game: &Game) -> u64 {
    let b = &game.beginning;
    // What was kept before a game could open in another year is known by the same number as ever.
    let mut bytes = to_bytes(&(&game.planet.name, &game.planet.settings, &game.region, &(b.start, b.full, b.settlers, b.seed, b.years_before), &game.givens));
    if b.year != calendar::FIRST_YEAR { bytes.extend(to_bytes(&b.year)); }
    fingerprint(&bytes)
}

pub(crate) fn next_id(game: &Game) -> HistoryId { HistoryId(game.histories.iter().map(|h| h.id.0 + 1).max().unwrap_or(0)) }

/// The history that was begun last among those the player lived.
pub(crate) fn last_played(game: &Game) -> Option<&History> { game.histories.iter().rev().find(|h| h.what == HistoryWhat::Played) }

#[cfg(test)]
mod tests {
    use super::*;

    /// A rule was changed in one history after another had parted from it. In that other one it has not happened.
    #[test]
    fn a_rule_changed_elsewhere_is_not_in_force() {
        let (key, before, after) = ("any", Day(3650), Day(18250));
        let set = |value: f64, day: Day| Edit { day, what: EditWhat::Given { key: key.to_string(), value }, off: false };
        let mut game = Game::new(String::new(), Default::default(), Default::default(), Default::default(), Default::default());
        game.histories[0].edits = vec![set(2.0, before), set(3.0, after)];
        let other = game.histories[0].part(HistoryId(1), before, HistoryWhat::Played);
        game.histories.push(other);
        let given = Given { key, value: 1.0, unit: "", mark: Mark::Chosen, source: "", says: "" };
        let at = |history: u32, day: Day| game.givens_on(HistoryId(history), day).get(&given);
        assert_eq!([at(0, before - 1), at(0, before), at(0, after)], [1.0, 2.0, 3.0]);
        assert_eq!([at(1, before), at(1, after)], [2.0, 2.0]);
    }
}
