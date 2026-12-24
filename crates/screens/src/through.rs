//! A way from town to town as one thing. On the ground it is many links, for wherever another road
//! joins it there is a corner; to whoever travels it is the road from Blackford to Amberholt.
//!
//! Which two towns a link is between is read from the routes on the board: of all pairs of towns whose
//! cheapest way for a load leads over it, the pair with the shortest. What of that route is of the same
//! kind of going, by land or by water or on rails, and hangs together is the way.

use base::*;
use board::Board;
use facts::Medium;
use record::Sight;
use std::sync::{Arc, Mutex, Weak};

/// For every link the two towns it lies between, by the shortest route that uses it.
struct Between(Vec<Option<(f32, TownId, TownId)>>);

/// The last board that was looked through. A card asks for every picture.
static LAST: Mutex<Vec<(Weak<Board>, Arc<Between>)>> = Mutex::new(Vec::new());

fn between(sight: &Sight) -> Arc<Between> {
    let mine = |b: &Weak<Board>| b.upgrade().is_some_and(|b| Arc::ptr_eq(&b, &sight.board));
    if let Ok(last) = LAST.lock()
        && let Some(found) = last.iter().find(|l| mine(&l.0))
    {
        return found.1.clone();
    }
    let mut of: Vec<Option<(f32, TownId, TownId)>> = vec![None; sight.ways.links.len()];
    for (a, routes) in sight.board.routes.iter() {
        for (b, route) in routes.loads.iter().filter(|(b, _)| a < *b) {
            let Some(route) = route else { continue };
            for (link, _) in &route.links {
                if let Some(best) = of.get_mut(link.index()) && best.is_none_or(|x| (route.km, a, b) < x) { *best = Some((route.km, a, b)); }
            }
        }
    }
    let out = Arc::new(Between(of));
    if let Ok(mut last) = LAST.lock() {
        // One for the picture and one for a history beside it.
        last.retain(|l| l.0.strong_count() > 0);
        last.truncate(1);
        last.insert(0, (Arc::downgrade(&sight.board), out.clone()));
    }
    out
}

/// A way between two towns: its links in their order, and for each whether it goes from its first end
/// to its second.
pub(crate) struct Through { pub towns: [TownId; 2], pub run: Vec<(LinkId, bool)>, pub km: f64 }

fn medium(sight: &Sight, link: LinkId) -> Option<Medium> { Some(sight.facts.way_kinds.get(sight.ways.links.get(link)?.kind)?.medium) }

/// The way that a link is a piece of. None for a river, and for a lane that no trade between towns
/// goes by.
pub(crate) fn through(sight: &Sight, link: LinkId) -> Option<Through> {
    if sight.ways.is_natural(link) { return None; }
    let (_, a, b) = (*between(sight).0.get(link.index())?)?;
    let route = sight.board.routes.get(a)?.loads.get(b)?.as_ref()?;
    let at = route.links.iter().position(|l| l.0 == link)?;
    let mine = medium(sight, link)?;
    let same = |l: &(LinkId, bool)| medium(sight, l.0) == Some(mine) && !sight.ways.is_natural(l.0);
    let from = route.links[..at].iter().rposition(|l| !same(l)).map_or(0, |i| i + 1);
    let to = route.links[at..].iter().position(|l| !same(l)).map_or(route.links.len(), |i| at + i);
    let run = route.links[from..to].to_vec();
    let km = run.iter().filter_map(|l| sight.ways.links.get(l.0)).map(|l| l.length_m / 1000.0).sum();
    // Where a road ends at a quay the way goes on by water, and it is named by the towns at its own ends.
    let spot = |(l, forth): (LinkId, bool), last: bool| sight.ways.links.get(l).and_then(|x| sight.ways.nodes.get(x.ends[usize::from(forth == last)])).map(|n| n.at);
    let town = |s: Option<Spot>| s.and_then(|s| crate::naming::nearest_town(sight, s));
    let ends = [town(spot(run[0], false)), town(spot(run[run.len() - 1], true))];
    let towns = match ends { [Some(x), Some(y)] if x != y => [x, y], _ => [a, b] };
    Some(Through { towns, run, km })
}

/// What a tonne pays from the one town to the other with the way and without it.
#[derive(Clone, Copy)]
pub(crate) struct Saving { pub with: f64, pub without: f64, pub hours: [f64; 2], pub km: [f64; 2] }

/// Reckoned on a copy of the ways out of which it has been taken. Some tenths of a second: for a thread
/// of its own.
pub(crate) fn saving(sight: &Sight, of: &Through) -> Option<Saving> {
    let town = |t: TownId| sight.board.towns.get(t).map(|t| t.middle);
    let (from, to) = (town(of.towns[0])?, town(of.towns[1])?);
    let rates = &sight.board.rates;
    let route = |w: &ways::Ways| w.route(&sight.land, from, to, rates, facts::Travels::Sacks, &sight.facts);
    let with = route(&sight.ways)?;
    let mut less = (*sight.ways).clone();
    for (link, _) in &of.run { let _ = less.act(ways::WayAct::Close { link: *link }, sight.day); }
    let without = route(&less)?;
    Some(Saving { with: with.tonne, without: without.tonne, hours: [f64::from(with.hours), f64::from(without.hours)], km: [f64::from(with.km), f64::from(without.km)] })
}
