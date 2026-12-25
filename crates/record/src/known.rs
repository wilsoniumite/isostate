//! What a town is known for beyond its own fields. Read from the board and from what is written down of it.

use crate::{At, MeasureId, Record, Sight, ask};
use base::*;

/// What a town is known for: the good of which it has sent most away to others in the last twelve months, by its worth
/// and without what came back of it. The firewood, bread and shirts that every town makes for itself are nobody's name.
///
/// Where nothing leaves the town it is what it makes most of beside other towns of its size.
pub(crate) fn known_for(r: &Record, s: &Sight, town: TownId) -> Option<GoodId> {
    let b = &s.board;
    if town.index() >= b.wares.rows() { return None; }
    // At the price people are used to: a crumb at a mad price is no trade.
    let worth = |t: TownId, w: WareId, much: f64| { let l = &b.wares[(t, w)]; l.slow.or(l.price).map_or(0.0, |p| p.to_f64() * much) };
    let goods = || s.facts.find.good_ware.iter();
    let most = |of: &dyn Fn(WareId) -> f64| goods().map(|(g, w)| (of(*w), g)).filter(|x| x.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))).map(|x| x.1);
    // One month in three says as much as all of them: what passes is counted by the year on each page.
    let pages = || r.months.iter().rev().take(12).step_by(3);
    let mut sent = vec![0.0f64; s.facts.wares.len()];
    for (key, sign) in [("went", 1.0), ("came", -1.0)] {
        let Some(id) = MeasureId::of(key) else { continue };
        for (at, v) in pages().flat_map(|p| ask::every(r, p, id, At::Town(town))) { if let At::TownWare(_, w) = at { sent[w.index()] += sign * f64::from(v); } }
    }
    // On the first evening nothing is written down yet, but what has gone to and fro is on the board.
    if r.months.is_empty() { for (_, w) in goods() { let l = &b.wares[(town, *w)]; sent[w.index()] = (l.went - l.came).to_f64(); } }
    if let Some(g) = most(&|w| worth(town, w, sent[w.index()])) { return Some(g); }
    // Of all that the towns make, the part that is this good, and what this town would make of it if it were like the others.
    let made = |t: TownId, w: WareId| worth(t, w, b.wares[(t, w)].made.to_f64());
    let all = |w: WareId| b.towns_alive().map(|(t, _)| made(t, w)).sum::<f64>();
    let (here, everywhere) = goods().fold((0.0, 0.0), |n, (_, w)| (n.0 + made(town, *w), n.1 + all(*w)));
    most(&|w| made(town, w) - here * all(w) / everywhere.max(1e-9))
}
