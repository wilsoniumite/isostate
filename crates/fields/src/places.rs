//! Places at work that go along with the land.
//!
//! When a tract sells in another town its fields are farmed by the farms of that town, and those
//! who were hired for them live beside them still. So as large a part of the promises of work goes
//! over as of the hands who go. The books know no farm that is cut in two, only the farms of
//! one town and those of another, and so each promise is made again in two parts.

use crate::Fields;
use crate::town::*;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Deal, Terms};
use cost::roll::Place;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Hands who have come under another town.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Places {
    to: GroupId,
    town: TownId,
    share: f32,
    /// The promises that go over in part.
    from: Vec<(DealId, Key)>,
    /// Once that is done: which of the new ones are paid partly in corn, and how much an hour.
    corn: Vec<(Key, f64)>,
    made: Option<Day>,
}

/// A town is given up, and tomorrow all that its farms had promised is a promise of those of another.
/// Which of them those were has to be known when it is told who went where.
pub(crate) fn leave(f: &mut Fields, look: &Look, town: TownId) {
    f.left.extend(look.books.owes(Party::Farms(town)).into_iter().filter_map(|id| {
        let d = look.books.deal(id);
        let Party::Group(g) = d.to else { return None };
        matches!(d.terms, Terms::Job { .. }).then_some((look.day, g, id, d.key))
    }));
}

/// So large a part of a group is the group `to` of another town now.
pub(crate) fn come(f: &mut Fields, look: &Look, from: GroupId, to: GroupId, town: TownId, share: f32) {
    let left: Vec<(DealId, Key)> = f.left.iter().filter(|l| l.1 == from).map(|l| (l.2, l.3)).collect();
    let deals = if left.is_empty() {
        look.books.is_owed(Party::Group(from)).into_iter().filter(|id| matches!(look.books.deal(*id).from, Party::Farms(t) if t != town)).map(|id| (id, look.books.deal(id).key)).collect()
    } else { left };
    if share > 0.0 && !deals.is_empty() { f.places.push(Places { to, town, share: share.min(1.0), from: deals, corn: Vec::new(), made: None }); }
}

/// Once both have a purse in the new town the promises are parted. On the morning after, those who
/// have a part of their wage in corn go on having it.
pub(crate) fn hand_over(f: &mut Fields, look: &Look, tray: &mut Tray) {
    // Within a week it is told who went where.
    f.left.retain(|l| look.day - l.0 < 7);
    // Less than one hand gives in a day is no place.
    let whole = cost::usual_day(look.givens, look.board);
    // Villages of one town may go to two others on one evening. What the first have taken of a place is gone, though the books say so only tomorrow.
    let mut left: BTreeMap<DealId, Amount> = BTreeMap::new();
    for mut p in std::mem::take(&mut f.places) {
        if p.made.is_some_and(|d| d < look.day) {
            let theirs = look.books.owes(Party::Farms(p.town));
            for (key, corn) in p.corn {
                let Some(id) = theirs.iter().copied().find(|id| look.books.deal(*id).key == key) else { continue };
                if let (Some(tf), Some(new)) = (f.towns.get_mut(p.town.index()), Place::in_books(look.books, id)) { tf.in_corn.comes(Place { wage: new.wage + corn, in_kind: corn, ..new }); }
            }
            continue;
        }
        // The family may have moved in with another since.
        let Some(Party::Group(to)) = look.who_now(Party::Group(p.to)) else { continue };
        p.to = to;
        if !f.towns.get(p.town.index()).is_some_and(|t| t.alive) { continue; }
        let (Some(pays), Some(paid)) = (look.books.purse_at(Party::Farms(p.town), p.town), look.books.purse_at(Party::Group(p.to), p.town)) else {
            f.places.push(p);
            continue;
        };
        for (n, (id, key)) in std::mem::take(&mut p.from).into_iter().enumerate() {
            let Some(d) = look.books.get_deal(id).filter(|d| d.key == key && d.ended.is_none()) else { continue };
            let (Party::Farms(was), Terms::Job { trade, hours_a_day, wage }) = (d.from, d.terms.clone()) else { continue };
            let hours_a_day = left.get(&id).copied().unwrap_or(hours_a_day);
            if was == p.town || !hours_a_day.is_some() { continue; }
            // The place of one man goes or stays.
            let all = hours_a_day.to_f64();
            let goes = if all * p.share as f64 >= whole && all * (1.0 - p.share as f64) >= whole {
                hours_a_day.share(p.share as f64)
            } else if look.luck(key, "whose place it is").nth(n as i64).happens(p.share as f64) { hours_a_day } else { Amount::NONE };
            if !goes.is_some() { continue; }
            let part = goes.to_f64() / all;
            let stays = hours_a_day - goes;
            // Of a place that is parted both pay on the same day of the week, each his part and for the whole of it. One that goes whole is ended here, and ending it
            // pays it up to today.
            let since = if stays.is_some() { d.since } else { look.day };
            let new = Deal { key: key.and(p.town.0 as u64).and(look.day.0 as i64 as u64), from: Party::Farms(p.town), from_purse: pays, to: Party::Group(p.to), to_purse: paid, terms: Terms::Job { trade, hours_a_day: goes, wage }, since, behind: d.behind.share(part), missed: d.missed, ..d.clone() };
            left.insert(id, stays);
            tray.book(d.from, TAG_DEAL, if stays.is_some() { BookAct::Alter { deal: id, terms: Terms::Job { trade, hours_a_day: stays, wage }, until: d.until } } else { BookAct::End { deal: id } });
            let farmhand = f.lay.ids.farmhand == Some(trade);
            let skill = if farmhand { 1.0 } else { f.lay.ids.harvesters.filter(|h| h.0 == trade).map_or(0.0, |h| h.1) };
            let hands = goes.to_f64() as f32 * skill;
            if let Some(old) = f.towns.get_mut(was.index()) {
                old.hands = (old.hands - hands).max(0.0);
                if let Some(had) = old.in_corn.iter().find(|b| b.deal == id) { p.corn.push((new.key, had.in_kind)); }
            }
            f.towns[p.town.index()].hands += hands;
            tray.book(new.from, TAG_DEAL, BookAct::Agree(new));
        }
        p.made = Some(look.day);
        if !p.corn.is_empty() { f.places.push(p); }
    }
}
