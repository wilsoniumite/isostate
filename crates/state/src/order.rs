//! How far the laws are heeded: as far as somebody is paid to uphold them (design page 12, "Where no
//! government reaches").
//!
//! Each question of law that orders what people do among themselves says in the facts who upholds it: the
//! clerks of a town, its constables, or the judges at the seat. People count on them more slowly than they come
//! and go, as they do on a court. A town with half of the constables that it should have sees half of its laws
//! kept: which of them go first is drawn once for each town and law, so none of them hangs on one number for the whole
//! region, and the constable who looks away from children in a mill is another man than the one who
//! looks away from a journeyman without his seven years.
//!
//! Where nobody upholds a law things are as the facts say they are without it (`Law::without`), whichever answer is
//! in force on paper. That is posted on the page of the town, or of the region for what the judges uphold,
//! and there everybody reads it who asks for that law anyway. No other part needs to know of this.
//!
//! What a law has the government take or pay goes as far as its own clerks do ([`State::seen_to`]): with half of
//! them half of the doors are knocked at. Where no government stands such laws say nothing at all.

use crate::{State, given::*, hall::Doing};
use base::*;
use board::{Change, Happening, Look, Thing, Tray, What};
use facts::{Catalogue, Law, Task, Upholds};
use serde::{Deserialize, Serialize};

/// How far people of a town count on those who uphold its laws, 0 to 1, and which laws nobody upholds there.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Order { pub clerks: f64, pub watch: f64, pub loose: Vec<LawId> }

impl Order {
    /// Of a town whose clerks and constables have been there for as long as anybody remembers.
    pub fn of_old() -> Order { Order { clerks: 1.0, watch: 1.0, loose: Vec::new() } }
    /// Of a place where there has never been anybody to uphold a law. What the judges uphold is said for the whole region.
    fn none(all: &Catalogue) -> Order { Order { loose: all.laws.iter().filter(|(_, l)| l.upheld_by.is_some_and(|by| by != Upholds::Court)).map(|l| l.0).collect(), ..Order::default() } }
    fn of(&self, by: Upholds) -> f64 { match by { Upholds::Clerks => self.clerks, Upholds::Watch => self.watch, Upholds::Court => 1.0 } }
}

/// So large a part of those who should be there has to be for this law to be heeded in this place.
fn asks(look: &Look, law: &Law, place: Key) -> f64 {
    let (from, spread) = (look.given(&HEEDED_FROM), look.given(&HEEDED_SPREAD));
    look.chance.who(law.key).who(place).why("how many it takes to uphold it").between(from - spread, from + spread).clamp(0.02, 0.98)
}

/// Is a law heeded, where so large a part of those is there who uphold it? What has been given up takes some more of them to
/// bring back than it took to keep.
fn heeded(asks: f64, there: f64, was: bool) -> bool {
    const MORE: f64 = 0.1;
    there >= if was { asks } else { (asks + MORE).min(0.99) }
}

/// Once a month in each town, and at the seat for what the judges uphold.
pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray) {
    // Whose clerks and constables look after a market without a council: the nearest town's that has one.
    for (t, line) in look.board.towns_alive() {
        if !look.turn(line.key, crate::sums::MONTH, "what its people count on") { continue; }
        let moves = (crate::sums::MONTH as f64 / (look.given(&COURT_YEARS).max(0.1) * rate::YEAR)).min(1.0);
        let there = nearest(s, look, t).map_or([0.0; 2], |n| {
            let hall = &s.councils[n].hall;
            [hall.share_of(Doing::Clerks), hall.share_of(Doing::Watch)]
        });
        let Some(c) = s.councils.get_mut(t) else { continue };
        c.order.clerks += (there[0] - c.order.clerks) * moves;
        c.order.watch += (there[1] - c.order.watch) * moves;
        for (id, law) in look.facts.laws.iter() {
            let Some(by) = law.upheld_by.filter(|by| *by != Upholds::Court) else { continue };
            let was = !c.order.loose.contains(&id);
            let now = heeded(asks(look, law, line.key), c.order.of(by), was);
            if now == was { continue; }
            if now { c.order.loose.retain(|l| *l != id); } else { c.order.loose.push(id); }
            if s.book.differs(look.facts, id) { tell(look, tray, id, Some(t), by, now); }
        }
    }
    let seat = key_of("government");
    if !look.turn(seat, crate::sums::MONTH, "what the region counts on") { return; }
    for (id, law) in look.facts.laws.iter().filter(|(_, l)| l.upheld_by == Some(Upholds::Court)) {
        let was = !s.book.is_loose(id);
        let now = heeded(asks(look, law, seat), s.court, was);
        if now == was { continue; }
        s.book.loosen(id, !now);
        if s.book.differs(look.facts, id) { tell(look, tray, id, None, Upholds::Court, now); }
    }
}

/// The town whose council looks after a market: its own, or the nearest within two days with a cart.
fn nearest(s: &State, look: &Look, t: TownId) -> Option<TownId> { next_council(s, look, t, look.given(&cost::given::FAR_KM) * 1000.0) }

/// The nearest town to a market that has a council, itself if it has one, and no further off than `far` metres.
pub(crate) fn next_council(s: &State, look: &Look, t: TownId, far: f64) -> Option<TownId> {
    let stands = |t: TownId| s.councils.get(t).is_some_and(|c| c.stands);
    if stands(t) { return Some(t); }
    let at = look.board.towns.get(t)?.middle;
    look.board.towns_alive().filter(|(o, _)| stands(*o)).map(|(o, l)| (l.middle.far(at), o)).filter(|o| o.0 <= far).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|o| o.1)
}

/// A market that begins on the way: whoever comes to it has counted on the constables of the town that he came to until now, and
/// where none was near there never were any.
pub(crate) fn begins(s: &State, look: &Look, t: TownId) -> Order { nearest(s, look, t).map_or_else(|| Order::none(look.facts), |n| s.councils[n].order.clone()) }

/// The markets of an old country that have no council: those within two days of a town that has one have counted on its
/// constables for as long as anybody remembers, and the others never had any.
pub(crate) fn as_ever(s: &mut State, look: &Look, opening: &board::Opening) {
    let far = look.given(&cost::given::FAR_KM) * 1000.0;
    let stands: Vec<Spot> = opening.towns.iter().enumerate().filter(|(i, _)| s.councils.get(TownId::new(*i)).is_some_and(|c| c.stands)).map(|(_, t)| t.at).collect();
    for (i, t) in opening.towns.iter().enumerate() {
        let near = stands.iter().any(|at| at.far(t.at) <= far);
        if let Some(c) = s.councils.get_mut(TownId::new(i)) { c.order = if near { Order::of_old() } else { Order::none(look.facts) }; }
    }
}

/// New land: nobody upholds anything yet. Of the judges that is said for the region, and they take it back there. What clerks and constables
/// uphold is said town by town, as everywhere, so that it holds in a town from the day on which its people count on theirs.
pub(crate) fn none_yet(s: &mut State, all: &Catalogue) {
    for (id, _) in all.laws.iter().filter(|(_, l)| l.upheld_by == Some(Upholds::Court)) { s.book.loosen(id, true); }
    for c in s.councils.rows_mut() { c.order = Order::none(all); }
}

/// What holds in one town beside the page of the region, for the board: how things are without those laws that nobody
/// upholds there.
pub(crate) fn posted(order: &Order, all: &Catalogue) -> Vec<(String, Option<String>, Change)> {
    order.loose.iter().filter_map(|l| all.laws.get(*l)).flat_map(|l| &l.without).filter_map(crate::laws::change).collect()
}

/// The part of the people of the region among whom a law is kept, and the towns where it is not.
pub(crate) fn kept(s: &State, look: &board::Night, towns: &Table<TownId, board::TownLine>, id: LawId) -> (f32, Vec<TownId>) {
    let Some(law) = look.facts.laws.get(id) else { return (0.0, Vec::new()) };
    // "Their families keep them" orders nobody to do anything, and nobody can fail to keep it.
    if s.book.forced || !s.book.differs(look.facts, id) { return (1.0, Vec::new()); }
    match law.upheld_by {
        // Who has a voice: nobody has to be minded for that.
        None if crate::laws::waits_for_politics(law) => (1.0, Vec::new()),
        // As far as the government's own clerks come.
        None => (if s.stands { s.seen_to() as f32 } else { 0.0 }, Vec::new()),
        Some(Upholds::Court) => (if s.book.is_loose(id) { 0.0 } else { 1.0 }, Vec::new()),
        Some(_) => {
            let (mut all, mut keep, mut loose) = (0.0, 0.0, Vec::new());
            for (t, line) in towns.iter().filter(|(_, t)| t.gone.is_none()) {
                let n = line.everybody() as f64;
                all += n;
                if s.councils.get(t).is_some_and(|c| c.order.loose.contains(&id)) { loose.push(t); } else { keep += n; }
            }
            (if all > 0.0 { (keep / all) as f32 } else { 0.0 }, loose)
        }
    }
}

fn tell(look: &Look, tray: &mut Tray, law: LawId, town: Option<TownId>, by: Upholds, now: bool) {
    let who = match by { Upholds::Clerks => "clerks", Upholds::Watch => "watch", Upholds::Court => "court" };
    let said = Said::new(match (town.is_some(), now) { (true, false) => "state.loose.town", (true, true) => "state.kept.town", (false, false) => "state.loose", (false, true) => "state.kept" }).with(Arg::Law(law));
    tray.tell(Happening {
        day: look.day,
        what: What::LawChanged,
        of: std::iter::once(Thing::Law(law)).chain(town.map(Thing::Town)).collect(),
        at: town.and_then(|t| look.board.towns.get(t)).map(|l| l.middle),
        said: match town { Some(t) => said.with(Arg::Town(t)), None => said },
        because: Some(Said::new(format!("state.because.{}.{who}", if now { "upheld" } else { "nobody" }))),
        weight: if town.is_some() { 0.4 } else { 2.0 },
    });
}

/// What a government needs beside the hope of taxes before it is one: people who can write to sit at its desks,
/// and coin to pay them with until the first taxes are in.
pub(crate) struct Founds { pub writers: f64, pub chest: f64 }

pub(crate) fn founds(look: &Look, town: TownId) -> Option<Founds> {
    let clerk = crate::hall::a_year_of(look, town, Task::Clerking)?;
    let writers = look.board.living.get(town).map_or(0.0, |l| l.schooled as f64 * l.ages.iter().skip(4).map(|n| (n[0] + n[1]) as f64).sum::<f64>());
    Some(Founds { writers, chest: clerk * look.given(&LEAST_CLERKS) * look.given(&IN_HAND) / 12.0 })
}
