//! One number at every place that has it, as a view wants it: out of the record, narrowed
//! to a good or a group, taken for each head or km², and turned into change where a trend
//! is asked for.

use crate::{Asked, Chosen, Drawn, Per, View, change, ends, ground};
use base::*;
use record::{At, Measure, MeasureId, Over, Record, Scale, Sight, WHOLE};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Debug)]
pub(crate) struct Numbers {
    pub over: Over,
    pub unit: Unit,
    pub scale: Scale,
    /// In the order of the places.
    pub at: Vec<(At, f32)>,
}

impl Numbers {
    pub fn none(over: Over) -> Numbers { Numbers { over, unit: Unit::Count, scale: Scale::Even, at: Vec::new() } }
    pub fn get(&self, at: At) -> Option<f32> { self.at.binary_search_by_key(&at, |a| a.0).ok().map(|i| self.at[i].1) }
    pub fn towns(&self) -> impl Iterator<Item = (TownId, f32)> + '_ { self.at.iter().filter_map(|(at, v)| town_of(*at).map(|t| (t, *v))) }
}

/// The town a figure belongs to by its own name.
pub(crate) fn town_of(at: At) -> Option<TownId> {
    match at {
        At::Town(t) | At::TownWare(t, _) | At::TownIdea(t, _) | At::Living(t, _) => Some(t),
        _ => None,
    }
}

pub(crate) fn measure_of(view: &View) -> Option<(MeasureId, &'static Measure)> {
    let id = MeasureId::of(view.measure?)?;
    Some((id, id.measure()))
}

/// Can it be coloured by its change? Not the year in which something came to be, and not
/// ore, which only ever grows less.
pub(crate) fn can_change(view: &View) -> bool { measure_of(view).is_some_and(|(_, m)| m.unit != Unit::Year && m.over != Over::Beds) }

/// What the record is to be asked for: the ware, the idea or the group, at no place in
/// particular. None where the view still needs to be told.
pub(crate) fn narrowed(asked: &Asked, over: Over) -> Option<At> {
    let c = asked.chosen;
    Some(match over {
        Over::Wares => At::Ware(c.ware?),
        Over::TownWares => At::TownWare(WHOLE, c.ware?),
        Over::Pairs => At::Between(WHOLE, WHOLE, c.ware?),
        Over::TownIdeas => At::TownIdea(WHOLE, c.idea?),
        Over::Livings => At::Living(WHOLE, c.lives_on? as u8),
        Over::GroupWants => return None,
        _ => At::Region,
    })
}

/// Is this place's figure of the thing asked for?
pub(crate) fn same_thing(of: At, at: At) -> bool {
    match (of, at) {
        (At::TownWare(_, a) | At::Ware(a), At::TownWare(_, b) | At::Ware(b) | At::Between(_, _, b)) => a == b,
        (At::Between(_, _, a), At::Between(_, _, b)) => a == b,
        (At::TownIdea(_, a) | At::Idea(a), At::TownIdea(_, b) | At::Idea(b)) => a == b,
        (At::Living(_, a), At::Living(_, b)) => a == b,
        (At::GroupWant(_, a), At::GroupWant(_, b)) => a == b,
        _ => true,
    }
}

/// Is this a figure of a place of that kind, and not a total that came along?
fn of_kind(over: Over, at: At) -> bool {
    matches!(
        (over, at),
        (Over::Region, At::Region)
            | (Over::Towns, At::Town(_))
            | (Over::Tracts, At::Tract(_))
            | (Over::Links, At::Link(_))
            | (Over::Works, At::Works(_))
            | (Over::Groups, At::Group(_))
            | (Over::Banks, At::Bank(_))
            | (Over::Beds, At::Bed(_))
            | (Over::Wares, At::Ware(_))
            | (Over::TownWares, At::TownWare(..))
            | (Over::TownIdeas, At::TownIdea(..))
            | (Over::Pairs, At::Between(..))
            | (Over::Livings, At::Living(..))
            | (Over::GroupWants, At::GroupWant(..))
    )
}

/// A measure everywhere on a day, as it was taken down. In the first month, before any page
/// is written, there is only the day itself to read from.
pub(crate) fn fetch(sight: &Sight, record: &Record, id: MeasureId, of: At, day: Day) -> Vec<(At, f32)> {
    let measure = id.measure();
    let mut all = record.everywhere(id, of, day);
    if record.last().is_none() {
        (measure.read)(sight, &mut |at, v| all.push((at, v)));
    }
    all.retain(|(at, v)| v.is_finite() && of_kind(measure.over, *at) && same_thing(of, *at));
    all.sort_unstable_by_key(|a| a.0);
    all.dedup_by_key(|a| a.0);
    all
}

/// Is it kept of something that lives in a town and has no ground of its own?
pub(crate) fn is_gathered(over: Over) -> bool { matches!(over, Over::Groups | Over::Banks | Over::Works) }

fn by_town(asked: &Asked, id: MeasureId, day: Day) -> Vec<(At, f32)> {
    let mut all: Vec<(At, f32)> = asked.record.by_town(id, day).into_iter().filter(|r| r.1.is_finite()).map(|(t, v)| (At::Town(t), v)).collect();
    all.sort_unstable_by_key(|a| a.0);
    all
}

/// The numbers of a view on a day, before any change is taken.
pub(crate) fn on(asked: &Asked, view: &View, day: Day) -> Option<Numbers> {
    if let Some(own) = view.hooks.own { return Some(own(asked, day)); }
    let (id, measure) = measure_of(view)?;
    let of = narrowed(asked, measure.over)?;
    // Groups, banks and works have no ground of their own to colour: the record adds them up
    // for their towns.
    let gathered = is_gathered(measure.over) && view.drawn != Drawn::Squares;
    let at = if gathered { by_town(asked, id, day) } else { fetch(asked.sight, asked.record, id, of, day) };
    let mut all = Numbers {
        over: if gathered { Over::Towns } else { measure.over },
        unit: id.unit_at(at.first().map_or(of, |a| a.0), &asked.sight.facts),
        scale: view.hooks.scale.unwrap_or(measure.scale),
        at,
    };
    per(asked.sight, view.per, &mut all);
    if let Some(more) = view.hooks.more { more(asked, day, &mut all); }
    Some(all)
}

/// Is a unit already so much for each head or each piece of ground?
fn is_per(unit: Unit) -> bool { matches!(unit, Unit::PerHead | Unit::PerHectare | Unit::PerSquareKm | Unit::PoundsAHead | Unit::PoundsAHectare | Unit::PoundsASquareKm | Unit::Share | Unit::ShareAYear | Unit::Ratio) }

/// A total of a wide place is large for being wide, so on the ground it is always taken
/// for each km², hectare or head.
fn per(sight: &Sight, by: Per, all: &mut Numbers) {
    if by == Per::AsIs || is_per(all.unit) { return; }
    all.at.retain_mut(|(at, v)| match size(sight, *at, by) {
        Some(n) if n > 0.0 => {
            *v /= n;
            true
        }
        _ => false,
    });
    let coin = matches!(all.unit, Unit::Pounds | Unit::PoundsAYear);
    all.unit = match by {
        Per::Head if coin => Unit::PoundsAHead,
        Per::Km2 if coin => Unit::PoundsASquareKm,
        Per::Hectare if coin => Unit::PoundsAHectare,
        Per::Head => Unit::PerHead,
        Per::Km2 => Unit::PerSquareKm,
        Per::Hectare => Unit::PerHectare,
        Per::AsIs => all.unit,
    };
}

/// How many heads, km² or hectares a place has.
pub(crate) fn size(sight: &Sight, at: At, by: Per) -> Option<f32> {
    let town = town_of(at).and_then(|t| sight.board.towns.get(t));
    let km2 = match at {
        At::Tract(t) => sight.land.tracts.get(t).map(|t| t.area_m2 as f32 / 1e6),
        _ => town.map(|t| t.area_km2),
    };
    match by {
        Per::AsIs => Some(1.0),
        // Whoever lives on its land makes and buys there as well.
        Per::Head => town.map(|t| t.everybody() as f32),
        Per::Km2 => km2,
        Per::Hectare => km2.map(|a| a * 100.0),
    }
}

/// The numbers of a view on its day; and the change since another day or beside another
/// history, where that is what is shown.
pub(crate) struct Shown {
    pub level: Numbers,
    pub change: Option<Numbers>,
    tracts: OnceLock<Vec<f32>>,
}

impl Shown {
    /// What the colours, the figures and the pointer go by: the change where one is shown.
    pub fn numbers(&self) -> &Numbers { self.change.as_ref().unwrap_or(&self.level) }
    /// The same for every tract, by its number.
    pub fn ground(&self, asked: &Asked) -> &[f32] { self.tracts.get_or_init(|| ground::by_tract(asked, self.numbers())) }
}

/// What was asked, on which day of which history.
#[derive(Clone, PartialEq)]
struct Question { chosen: Chosen, view: &'static str, history: u64, other: Option<u64>, day: Day, seen: Day, told: Day }

/// The last few answers. The pointer asks at every picture for what the map asked once.
static ANSWERS: Mutex<Vec<(Question, Arc<Shown>)>> = Mutex::new(Vec::new());
const ANSWERS_KEPT: usize = 12;

pub(crate) fn shown(asked: &Asked, view: &View) -> Option<Arc<Shown>> {
    let question = Question {
        chosen: asked.chosen.clone(),
        view: view.key,
        history: ends::history_until(asked.record, asked.day),
        other: asked.other.filter(|_| asked.chosen.against).map(|o| ends::history_until(o.1, asked.day)),
        day: asked.day,
        seen: asked.sight.day,
        // The same day may first be told from the year's end and then from its own month.
        told: asked.sight.board.day,
    };
    if let Ok(kept) = ANSWERS.lock() {
        if let Some(known) = kept.iter().find(|a| a.0 == question) { return Some(known.1.clone()); }
    }
    let (level, change) = work_out(asked, view)?;
    let answer = Arc::new(Shown { level, change, tracts: OnceLock::new() });
    if let Ok(mut kept) = ANSWERS.lock() {
        if kept.len() >= ANSWERS_KEPT { kept.remove(0); }
        kept.push((question, answer.clone()));
    }
    Some(answer)
}

fn work_out(asked: &Asked, view: &View) -> Option<(Numbers, Option<Numbers>)> {
    if asked.chosen.against {
        let level = on(asked, view, asked.day)?;
        let change = change::less_the_other(asked, view, &level);
        return Some((level, change));
    }
    let Some(since) = asked.since() else { return Some((on(asked, view, asked.day)?, None)) };
    let now = over_a_year(asked, view, asked.day)?;
    let then = over_a_year(asked, view, since)?;
    let change = change_between(asked.sight, &now, &then, since);
    Some((now, Some(change)))
}

/// The mean of the year that ends on a day, so that a trend compares harvests with
/// harvests and not June with January. Older years are kept whole and need no mean.
fn over_a_year(asked: &Asked, view: &View, day: Day) -> Option<Numbers> {
    let by_the_month = asked.record.last().is_some_and(|last| last - day < 10 * calendar::DAYS_IN_YEAR);
    let mut all = on(asked, view, day)?;
    let first = asked.record.first();
    if view.hooks.own.is_some() || !by_the_month { return Some(all); }
    let mut sums: BTreeMap<At, (f32, f32)> = all.at.iter().map(|(at, v)| (*at, (*v, 1.0))).collect();
    for back in [91, 182, 273] {
        let d = day - back;
        if first.is_none_or(|f| d < f) { break; }
        for (at, v) in on(asked, view, d)?.at {
            // Only for places that have the figure today: a town that is gone has no trend.
            if let Some(s) = sums.get_mut(&at) {
                s.0 += v;
                s.1 += 1.0;
            }
        }
    }
    all.at = sums.into_iter().map(|(at, (sum, n))| (at, sum / n)).collect();
    Some(all)
}

/// What came of each place between two days. What is counted by ratio changes by a share
/// of itself, everything else by so much. Land that bore nothing and does now has no
/// share to give and stands as growth without end, and the other way round. A plain amount
/// that was not there counts as nought.
///
/// A tract that has been split since is set against the piece it was cut from.
fn change_between(sight: &Sight, now: &Numbers, then: &Numbers, since: Day) -> Numbers {
    let by_ratio = now.scale == Scale::Ratio;
    let used = |v: Option<f32>| v.filter(|v| !by_ratio || *v > 0.0);
    let change = |n: f32, t: f32| if by_ratio { n / t - 1.0 } else { n - t };
    let at = if now.over == Over::Tracts {
        let was = |t: TractId| then.get(At::Tract(sight.land.as_of(t, since)));
        sight
            .land
            .in_use()
            .filter_map(|(t, _)| {
                let v = match (used(now.get(At::Tract(t))), used(was(t))) {
                    (Some(n), Some(t)) => change(n, t),
                    (Some(_), None) if by_ratio => f32::INFINITY,
                    (None, Some(_)) if by_ratio => f32::NEG_INFINITY,
                    (Some(n), None) if now.scale == Scale::Even => n,
                    (None, Some(t)) if now.scale == Scale::Even => -t,
                    _ => return None,
                };
                Some((At::Tract(t), v))
            })
            .collect()
    } else {
        // A town that had no figure then has not risen; it is new, or the good is.
        now.at.iter().filter_map(|(at, n)| Some((*at, change(used(Some(*n))?, used(then.get(*at))?)))).collect()
    };
    Numbers { over: now.over, unit: if by_ratio { Unit::Share } else { now.unit }, scale: Scale::Sides, at }
}
