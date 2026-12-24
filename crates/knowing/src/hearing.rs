//! Who hears whom (design page 22): the one reckoning by which whatever is told goes from town to town.
//! Each town is gone through on a day of its own every month, and what comes of it stands on the board
//! (`Board::hearing`).
//!
//! No rule here knows of mountains. A range makes the road between two towns longer in
//! hours, fewer people and goods pass, and so whoever lives behind it hears little.

use crate::{Knowing, given::*, seen::ROUND};
use base::*;
use board::{By, Ear, HearLine, Look};

/// So many of the towns one hears most from are listened to. The rest would add a few in
/// a hundred, and they are heard through the ones between.
const LISTENS_TO: usize = 24;

/// The towns whose turn it is, before anybody listens to them today.
pub(crate) fn today(k: &mut Knowing, look: &Look, towns: &[TownId]) {
    k.hears.clear();
    if towns.is_empty() { return; }
    let trade = trade_with(look, towns);
    for (n, &t) in towns.iter().enumerate() {
        if t.index() >= k.known.rows() { continue; }
        let from = talks(k, look, t, &trade[n]);
        k.hears.push((t, HearLine { day: look.day, from }));
        // Whoever came is part of the town after a year.
        let stay = 1.0 - ROUND as f32 / calendar::DAYS_IN_YEAR as f32;
        if let Some(came) = k.came.get_mut(t) {
            came.iter_mut().for_each(|c| c.1 *= stay);
            came.retain(|c| c.1 >= 0.5);
        }
    }
}

/// Pounds' worth of goods a month between each of these towns and every other, both ways:
/// whoever sells in a strange town looks about there too.
fn trade_with(look: &Look, towns: &[TownId]) -> Vec<Vec<f64>> {
    let all = look.board.towns.len();
    let mut slot = vec![usize::MAX; all];
    for (n, t) in towns.iter().enumerate() {
        if let Some(s) = slot.get_mut(t.index()) { *s = n; }
    }
    let mut out = vec![vec![0.0; all]; towns.len()];
    for f in &look.board.flows {
        let (a, b) = (f.from.index(), f.to.index());
        if a >= all || b >= all || a == b { continue; }
        if slot[b] != usize::MAX { out[slot[b]][a] += f.coin.to_f64(); }
        if slot[a] != usize::MAX { out[slot[a]][b] += f.coin.to_f64(); }
    }
    out
}

fn talks(k: &Knowing, look: &Look, t: TownId, trade: &[f64]) -> Vec<Ear> {
    // Whoever settles brings what he can do, to the town or to a farm that sells there.
    let people = look.board.towns[t].everybody().max(1) as f64;
    // Everything it sells and everything it buys from elsewhere.
    let turnover = (k.seen.turnover(t) + trade.iter().sum::<f64>()).max(1e-9);
    let routes = look.board.routes.get(t);
    let mut out: Vec<Ear> = Vec::new();
    for (s, line) in look.board.towns_alive() {
        if s == t || s.index() >= k.known.rows() { continue; }
        let came = k.came.get(t).and_then(|c| c.iter().find(|c| c.0 == s)).map_or(0.0, |c| c.1 as f64);
        let hours = routes.and_then(|r| r.people.get(s)).and_then(|r| r.as_ref()).map(|r| r.hours as f64);
        // Larger towns are visited more, though not in step with their size.
        let road = hours.map_or(0.0, |h| {
            maths::sqrt(line.people as f64 / 10_000.0) * maths::exp(-h / look.given(&VISIT_HOURS).max(1e-6))
        });
        let trade = look.given(&TALK_TRADE) * trade.get(s.index()).copied().unwrap_or(0.0) / turnover;
        let movers = look.given(&TALK_MOVERS) * came / people;
        let road = look.given(&TALK_ROAD) * road;
        let talk = trade + movers + road;
        if talk <= 1e-4 { continue; }
        let by = if trade >= movers && trade >= road { By::Trade } else if movers >= road { By::Movers } else { By::Road };
        out.push(Ear { town: s, by, talk });
    }
    out.sort_by(|a, b| b.talk.total_cmp(&a.talk).then(a.town.cmp(&b.town)));
    out.truncate(LISTENS_TO);
    out
}
