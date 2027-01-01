//! The number of a view at one place: under the pointer, on a card, on the timeline.

use crate::numbers::{measure_of, shown};
use crate::{Asked, Chosen, Needs};
use base::geo::Bounds;
use base::*;
use record::{At, Figure, Over, WHOLE};
use scene::{Disc, Layer};

/// The figure a view shows at a place. What is kept of tracts, works, groups and banks is
/// also kept for their town, and everything for the region. Anywhere else there is none: a
/// tract has no price, only the town it sells in.
pub(crate) fn figure(c: &Chosen, place: At) -> Option<Figure> {
    let (measure, m) = measure_of(c.view.view())?;
    let (town, own_ware, own_idea) = match place {
        At::Town(t) | At::Living(t, _) => (Some(t), None, None),
        At::TownWare(t, w) => (Some(t), Some(w), None),
        At::TownIdea(t, i) => (Some(t), None, Some(i)),
        At::Ware(w) => (None, Some(w), None),
        At::Idea(i) => (None, None, Some(i)),
        _ => (None, None, None),
    };
    let region = matches!(place, At::Region | At::Ware(_) | At::Idea(_));
    // What was chosen for the view goes before what the place itself names.
    let (ware, idea) = (c.ware.or(own_ware), c.idea.or(own_idea));
    let own = |fits: bool| if fits { Some(place) } else { town.map(At::Town).or(region.then_some(At::Region)) };
    let at = match m.over {
        Over::Region => At::Region,
        Over::Wares => At::Ware(ware?),
        Over::TownWares => match town {
            Some(t) => At::TownWare(t, ware?),
            None if region => At::Ware(ware?),
            None => return None,
        },
        Over::TownIdeas => match town {
            Some(t) => At::TownIdea(t, idea?),
            None if region => At::Idea(idea?),
            None => return None,
        },
        Over::Livings => At::Living(town.or(region.then_some(WHOLE))?, c.lives_on? as u8),
        Over::Towns => own(false)?,
        Over::Tracts => own(matches!(place, At::Tract(_)))?,
        Over::Works => own(matches!(place, At::Works(_)))?,
        Over::Groups => own(matches!(place, At::Group(_)))?,
        Over::Banks => own(matches!(place, At::Bank(_)))?,
        Over::Links => own(matches!(place, At::Link(_))).filter(|a| !matches!(a, At::Town(_)))?,
        Over::Beds => own(matches!(place, At::Bed(_))).filter(|a| !matches!(a, At::Town(_)))?,
        Over::Pairs | Over::GroupWants => matches!(place, At::Between(..) | At::GroupWant(..)).then_some(place)?,
    };
    Some(Figure { measure, at })
}

/// How many points from a line or a mark the pointer may rest and still mean it.
const NEAR_POINTS: f64 = 9.0;

/// The disc or square that one points at, anywhere on it, and of several the smallest, which lies on the others: the same that a click there means.
pub(crate) fn mark_at<'l>(asked: &Asked, layers: &'l [Layer], at: Spot) -> Option<&'l Disc> {
    let discs = layers.iter().filter_map(|l| if let Layer::Discs { discs } = l { Some(discs) } else { None }).flatten();
    discs.filter(|d| d.at.far(at) <= (d.across as f64 / 2.0).max(NEAR_POINTS) * asked.metres_a_point).min_by(|a, b| a.across.total_cmp(&b.across))
}

pub(crate) fn under(asked: &Asked, at: Spot) -> Option<(Figure, f32)> {
    let view = asked.view();
    let (_, measure) = measure_of(view)?;
    let place = match measure.over {
        Over::Links => At::Link(link_at(asked, at)?.0),
        Over::Works => At::Works(works_near(asked, at)?),
        Over::Beds => At::Bed(asked.sight.land.beds.iter().filter(|(b, l)| known(asked, *b) && l.edge.holds(at)).map(|b| b.0).next()?),
        Over::Tracts => At::Tract(asked.sight.land.tract_at(at)?),
        Over::Region => At::Region,
        Over::GroupWants => return None,
        _ => At::Town(town_at(asked, at)?),
    };
    let figure = figure(asked.chosen, place)?;
    // Read off the very numbers the map is made of, so that the two cannot differ.
    let shown = shown(asked, view)?;
    let value = match place {
        At::Tract(t) => shown.ground(asked).get(t.index()).copied(),
        _ => shown.numbers().get(figure.at),
    };
    value.filter(|v| !v.is_nan()).map(|v| (figure, v))
}

pub(crate) fn says(asked: &Asked, at: Spot) -> Option<Said> { asked.view().hooks.says.unwrap_or(says_number)(asked, at) }

/// The number that the view has there, and of what it is.
pub(crate) fn says_number(asked: &Asked, at: Spot) -> Option<Said> {
    let shown = shown(asked, asked.view())?;
    let changed = shown.change.is_some();
    let numbers = shown.numbers();
    let value = match numbers.over {
        Over::Tracts => shown.ground(asked).get(asked.sight.land.tract_at(at)?.index()).copied()?,
        _ => {
            let town = town_at(asked, at)?;
            numbers.towns().find(|t| t.0 == town)?.1
        }
    };
    if value == f32::INFINITY { return Some(Said::new("view.kind.newly_used")); }
    if value == f32::NEG_INFINITY { return Some(Said::new("view.kind.given_up")); }
    if value.is_nan() { return None; }
    // "Coal, price £0.41": the good, if there is one, then what the number is.
    let view = asked.view();
    let what = Arg::Phrase(measure_of(view).map_or_else(|| view.name(), |m| m.1.word()));
    let number = Arg::Number(value as f64, numbers.unit);
    let ware = asked.chosen.ware.filter(|_| view.needs == Needs::Good || view.may.contains(&Needs::Good));
    let word = match (ware.is_some(), changed, asked.chosen.against) {
        (true, true, true) => "view.under.ware.against",
        (true, true, false) => "view.under.ware.change",
        (true, false, _) => "view.under.ware",
        (false, true, true) => "view.under.against",
        (false, true, false) => "view.under.change",
        (false, false, _) => "view.under",
    };
    let mut said = Said::new(word).with(what).with(number);
    if let Some(since) = asked.since().filter(|_| !asked.chosen.against) { said = said.with(Arg::Year(since.year())); }
    // The ware stands last, so that the other arguments have the same places in all six.
    Some(match ware {
        Some(w) => said.with(Arg::Ware(w)),
        None => said,
    })
}

/// The town one points at: the one whose streets are there, or the market of the land.
pub(crate) fn town_at(asked: &Asked, at: Spot) -> Option<TownId> {
    streets_at(asked, at).or_else(|| asked.sight.board.tracts.get(asked.sight.land.tract_at(at)?)?.market)
}

/// The town whose streets are there.
pub(crate) fn streets_at(asked: &Asked, at: Spot) -> Option<TownId> {
    let board = &asked.sight.board;
    let built = |m2: i64| (m2.max(0) as f64 / std::f64::consts::PI).sqrt();
    let near = NEAR_POINTS * asked.metres_a_point;
    board
        .towns_alive()
        .map(|(t, l)| (t, l.middle.far(at) - built(l.built_m2).max(near)))
        .filter(|t| t.1 <= 0.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|t| t.0)
}

/// The way one points at, the busiest of those that are near enough.
pub(crate) fn link_at<'b>(asked: &'b Asked, at: Spot) -> Option<(LinkId, &'b ways::Link)> {
    let near = NEAR_POINTS * asked.metres_a_point;
    let ways = &asked.sight.ways;
    let load = |l: &ways::Link| l.tonnes[0] + l.tonnes[1] + (l.people[0] + l.people[1]) * 0.1;
    ways.links_in(&Bounds::of(&[at]).grown(near), asked.day)
        .into_iter()
        .filter_map(|id| ways.links.get(id).map(|l| (id, l)))
        .filter(|(_, l)| l.line.nearest(at).is_some_and(|n| n.2 <= near))
        .max_by(|a, b| load(a.1).total_cmp(&load(b.1)).then(b.0.cmp(&a.0)))
}

/// The works one points at.
pub(crate) fn works_near(asked: &Asked, at: Spot) -> Option<WorksId> {
    let near = NEAR_POINTS * asked.metres_a_point;
    let there = asked.sight.board.works.iter().filter(|(_, w)| w.state != board::WorksState::Gone);
    there
        .filter_map(|(id, _)| Some((id, crate::lay::works_at(asked, id)?.far(at))))
        .filter(|w| w.1 <= near)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|w| w.0)
}

/// Does the region know of a bed, or has the player asked to see what nobody has found?
pub(crate) fn known(asked: &Asked, bed: BedId) -> bool {
    let found = asked.sight.board.lodes.get(bed).and_then(|l| l.found).is_some_and(|d| d <= asked.day);
    found || asked.chosen.unknown_too
}
