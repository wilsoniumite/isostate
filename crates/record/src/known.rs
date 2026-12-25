//! What a town is known for beyond its own fields, and what the paper says of a country on its first
//! evening. Read from the board, like everything that is noticed here.

use crate::{At, MeasureId, Record, Sight, ask, papers};
use base::*;
use board::{Happening, Thing, What};
use facts::Catalogue;

/// What a town is known for: the good of which it has sent most away to others in the last five years, by its worth
/// and without what came back of it. The firewood, bread and shirts that every town makes for itself are nobody's name; and
/// what four towns send counts for each of them as much as its part of all that is sent, for nobody is known for what the next town has
/// as well.
///
/// Where nothing leaves the town it is what it makes most of beside other towns of its size.
pub(crate) fn known_for(r: &Record, s: &Sight, town: TownId) -> Option<GoodId> {
    let b = &s.board;
    if town.index() >= b.wares.rows() { return None; }
    // At the price people are used to: a crumb at a mad price is no trade.
    let worth = |t: TownId, w: WareId, much: f64| { let l = &b.wares[(t, w)]; l.slow.or(l.price).map_or(0.0, |p| p.to_f64() * much) };
    let meant = on_purpose(&s.facts);
    let goods = || s.facts.find.good_ware.iter().filter(|(g, _)| meant[g.index()]);
    let most = |of: &dyn Fn(WareId) -> f64| goods().map(|(g, w)| (of(*w), g)).filter(|x| x.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))).map(|x| x.1);
    // Five years, for a name lasts longer than a good harvest or a dear year: over twelve months alone each town was known for three or
    // four things within three years. One month in five says as much as all of them, since what passes is counted by the year on
    // each page, and every season has its turn.
    let pages = || r.months.iter().rev().take(60).step_by(5);
    let mut sent = vec![0.0f64; s.facts.wares.len()];
    // What went from here, and from all towns together.
    let mut went = vec![[0.0f64; 2]; s.facts.wares.len()];
    for (key, sign) in [("went", 1.0), ("came", -1.0)] {
        let Some(id) = MeasureId::of(key) else { continue };
        for (at, v) in pages().flat_map(|p| ask::every(r, p, id, At::Town(town))) {
            let At::TownWare(_, w) = at else { continue };
            sent[w.index()] += sign * f64::from(v);
            if sign > 0.0 { went[w.index()][0] += f64::from(v); }
        }
        if sign < 0.0 { continue; }
        for (at, v) in pages().flat_map(|p| ask::every(r, p, id, At::Region)) { if let At::Ware(w) = at { went[w.index()][1] += f64::from(v); } }
    }
    // On the first evening nothing is written down yet, but what has gone to and fro is on the board.
    if r.months.is_empty() {
        for (_, w) in goods() {
            let l = &b.wares[(town, *w)];
            sent[w.index()] = (l.went - l.came).to_f64();
            went[w.index()] = [l.went.to_f64(), b.towns_alive().map(|(t, _)| b.wares[(t, *w)].went.to_f64()).sum()];
        }
    }
    let part = |w: WareId| { let [here, all] = went[w.index()]; if all > 0.0 { (here / all).min(1.0) } else { 0.0 } };
    if let Some(g) = most(&|w| worth(town, w, sent[w.index()]) * part(w)) { return Some(g); }
    // Of all that the towns make, the part that is this good, and what this town would make of it if it were like the others.
    let made = |t: TownId, w: WareId| worth(t, w, b.wares[(t, w)].made.to_f64());
    let all = |w: WareId| b.towns_alive().map(|(t, _)| made(t, w)).sum::<f64>();
    let (here, everywhere) = goods().fold((0.0, 0.0), |n, (_, w)| (n.0 + made(town, *w), n.1 + all(*w)));
    most(&|w| made(town, w) - here * all(w) / everywhere.max(1e-9))
}

/// Which goods somebody makes, sows or keeps beasts for. The others come along with them, and a town that carts its dung
/// away is not known for that. What is made first stands first in the facts, and beasts of which nothing but one thing comes while they
/// live are kept for their work and their meat.
fn on_purpose(all: &Catalogue) -> Vec<bool> {
    let mut out = vec![false; all.goods.len()];
    let recipes = all.recipes.iter().map(|r| r.1.main());
    let crops = all.crops.iter().filter_map(|c| c.1.gives.first());
    let herds = all.herds.iter().flat_map(|h| std::iter::once(h.1.good).chain(h.1.gives.first().filter(|_| h.1.gives.len() > 1).map(|g| g.0)));
    for g in recipes.chain(crops.map(|g| g.0)).chain(herds) { out[g.index()] = true; }
    out
}

/// How the words begin that are told on the first evening.
pub(crate) const BEGINS: &str = "record.begins.";

/// Who lives here and what the towns are known for, told once, on the evening on which a country is first
/// looked at. For its first months nothing else may be worth a headline.
pub(crate) fn begins(r: &mut Record, s: &Sight) {
    if r.told.all().iter().take_while(|h| h.day <= s.day).any(|h| h.said.word.0.starts_with(BEGINS)) { return; }
    let count = |n: f64| Arg::Number(n, Unit::Count);
    let mut towns: Vec<(TownId, &board::TownLine)> = s.board.towns_alive().filter(|(_, t)| t.is_town()).collect();
    towns.sort_by(|a, b| b.1.people.cmp(&a.1.people).then(a.0.cmp(&b.0)));
    let (all, in_towns) = s.board.towns_alive().fold((0.0, 0.0), |n, (_, t)| (n.0 + t.everybody() as f64, n.1 + t.people as f64));
    if all < 1.0 { return; }
    // Large enough to slide in, and never one of the great events of its decade.
    let weight = papers::weight_of(1.8);
    let tell = |of: Vec<Thing>, at: Option<Spot>, said: Said, because: Option<Said>| Happening { day: s.day, what: What::TownOvertook, of, at, said, because, weight };
    let mut new = Vec::new();
    // Each good once: that a second town sends the same away says nothing new about the country.
    let mut named: Vec<(TownId, GoodId)> = Vec::new();
    for (t, _) in &towns {
        if named.len() == 4 { break; }
        if let Some(g) = known_for(r, s, *t).filter(|g| named.iter().all(|n| n.1 != *g)) { named.push((*t, g)); }
    }
    if let Some(((t, g), others)) = named.split_first() {
        let more = others.iter().fold(Said::new("record.begins.others"), |said, (t, g)| said.with(Arg::Town(*t)).with(Arg::Good(*g)));
        let word = if towns.first().is_some_and(|l| l.0 == *t) { "record.begins.largest" } else { "record.begins.known" };
        new.push(tell(vec![Thing::Town(*t), Thing::Good(*g)], s.board.towns.get(*t).map(|l| l.middle), Said::new(word).with(Arg::Town(*t)).with(Arg::Good(*g)), (!others.is_empty()).then_some(more)));
    }
    let land: f64 = s.board.groups.rows().iter().filter(|g| g.gone.is_none() && g.lives_on == board::LivesOn::Land).map(|g| (g.women + g.men + g.children) as f64).sum();
    // On new land there is no town yet, only the market where they have landed.
    let landed = s.board.towns_alive().max_by_key(|(t, l)| (l.everybody(), std::cmp::Reverse(*t))).filter(|_| towns.is_empty()).map(|l| l.0);
    let who = match landed {
        Some(t) => Said::new("record.begins.landed").with(count(all)).with(Arg::Town(t)),
        None => Said::new("record.begins.people").with(count(all)).with(count(towns.len() as f64)).with(Arg::Number(in_towns / all, Unit::Share)),
    };
    // Last, so that it stands at the top of the page, which begins with the newest.
    new.push(tell(
        vec![Thing::Region],
        None,
        who,
        (land > 0.0).then(|| Said::new("record.begins.land").with(Arg::Number(land / all, Unit::Share))),
    ));
    r.told.add(new);
}
