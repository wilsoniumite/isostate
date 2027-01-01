//! Names on the map: towns by their size, from nearer by the villages, and from closer still
//! the works and mines that have a name of their own. No two hide each other.
//!
//! The largest name is placed first and the rest where there is room left, in an order that
//! does not depend on the eye. So a name does not come and go because its neighbour grew by
//! a family, and holds its place while one moves about.

use crate::pick::aim::Aim;
use crate::pick::{ground_m, is_behind_land};
use crate::stage::tree::Watch;
use crate::{Eye, Label, Stage, water};
use base::*;
use board::{Thing, WorksState};
use glam::dvec3;
use land::name::LieKind;
use record::Sight;

/// How wide a letter and how high a line is, beside the height of the window. The drawing
/// has the letters themselves; this only keeps their places apart.
const LETTER: f64 = 0.0125;
const LINE: f64 = 0.034;
/// No more names than one can read.
const MOST: usize = 70;
/// From this far one can tell a works, in metres.
const WORKS_FROM_M: f64 = 9000.0;
/// And a large village. The nearer one comes the smaller are those that have their names.
const VILLAGES_FROM_M: f64 = 40_000.0;
const VILLAGE_A_KM: f64 = 14.0;

/// The text is lent: of thousands of names some seventy are written, and this is asked for every picture.
struct Name<'a> { at: [f64; 2], text: &'a str, of: Thing, weight: f64, key: Key, up_m: f64, lie: Option<LieKind> }

/// Of the land's own names no more than so many are on the window at once.
const MOST_OF_LAND: usize = 26;

/// The names of the land that suit the distance: a range from afar, a beck from near by. What is
/// wider than the window is left out as well, for one stands in the middle of it. This is asked
/// for every picture, so nothing is looked up here: see [`thing_there`].
fn of_the_land<'a>(land: &'a land::Land, eye: &Eye, watch: &Watch, names: &mut Vec<Name<'a>>) {
    let far = eye.far as f64 / 1000.0;
    let middle = Spot::from_m(eye.at[0], eye.at[1]);
    for (n, lie) in land.names().all.iter().enumerate() {
        // How large it is beside what is in view. A river is long and thin, and a summit is a
        // point, so each counts by a measure of its own.
        let large = match lie.kind {
            LieKind::River => lie.km * 0.4,
            LieKind::Summit | LieKind::Head => lie.km * 1.3,
            LieKind::Island | LieKind::Lake | LieKind::Bay => lie.km * 3.0,
            _ => lie.km,
        } / far;
        if large < 0.12 || (large > 6.0 && !matches!(lie.kind, LieKind::River | LieKind::Lake)) { continue; }
        // A river has its name in several places: the nearest to the eye is taken of those where
        // it is drawn at all.
        let drawn = |n: usize| match lie.reach.get(n) {
            Some(r) => { let (x, y) = lie.at[n].m(); land.reaches.get(*r).is_some_and(|r| water::is_drawn(r, watch.size_at([x, y]))) }
            None => true,
        };
        // The nearest first: only of that one, and of the next where it is not, has it to be asked.
        let mut left: Vec<(f64, usize)> = lie.at.iter().enumerate().map(|(n, at)| (at.far(middle), n)).collect();
        let nearest = loop {
            let Some(k) = (0..left.len()).min_by(|a, b| left[*a].0.total_cmp(&left[*b].0).then(left[*a].1.cmp(&left[*b].1))) else { break None };
            let (_, n) = left.swap_remove(k);
            if drawn(n) { break Some(n); }
        };
        let Some(n_at) = nearest else { continue };
        let of = lie.reach.get(n_at).map_or(Thing::Region, |r| Thing::Reach(*r));
        let (x, y) = lie.at[n_at].m();
        // After all towns and before the villages, the larger first.
        let weight = 0.991 + 0.008 * (large / 7.0).min(1.0);
        names.push(Name { at: [x, y], text: &lie.name, of, weight, key: Key(n as u64), up_m: 0.0, lie: Some(lie.kind) });
    }
}

/// What a click on a name of the land chooses, once it is known that there is room for it.
fn thing_there(land: &land::Land, n: &Name) -> Option<Thing> {
    let at = Spot::from_m(n.at[0], n.at[1]);
    match (n.lie, n.of) {
        (None, of) | (_, of @ Thing::Reach(_)) => Some(of),
        (Some(LieKind::Lake), _) if let Some(land::Wet::Lake(l)) = land.wet(at) => Some(Thing::Lake(l)),
        _ => land.tract_at(at).map(Thing::Tract),
    }
}

/// How much higher the name of a town stands when the town is small on the window, so that it
/// hides what lies behind the town and not its roofs. From near by there is room between them.
/// From low down its furthest roofs hide behind the nearest, and as high up as from above the name
/// would stand over the next town.
fn over(people: f64, far_m: f64, tip: f32) -> f64 {
    // About as far as its houses reach, at twenty thousand people to a square kilometre.
    let reach = maths::sqrt(people / 20_000.0 / maths::PI) * 1000.0 + 60.0;
    1.15 * reach * maths::ease(3.0, 8.5, far_m / reach) * (tip.tan() as f64).min(1.0)
}

pub(crate) fn labels(stage: &Stage, sight: &Sight, eye: &Eye) -> Vec<Label> {
    let hills = stage.inside.hills as f64;
    let land = &sight.land;
    let aim = Aim::of(eye, stage.stands_on(sight, eye) * hills);
    let watch = Watch::of(eye, land, stage.inside.hills, &stage.inside.highs);
    // A cut runs across the spot looked at, and what is nearer has been taken away, and its name with it.
    let (east, north) = (maths::sin(eye.turn as f64), maths::cos(eye.turn as f64));
    let is_there = |p: [f64; 2]| !stage.inside.cut || (p[0] - eye.at[0]) * east + (p[1] - eye.at[1]) * north >= 0.0;
    let mut names: Vec<Name> = Vec::new();
    for (id, t) in sight.board.towns_alive() {
        let (x, y) = t.middle.m();
        // A little above the roofs.
        names.push(Name { at: [x, y], text: &t.name, of: Thing::Town(id), weight: t.people as f64 + if t.seat { 500.0 } else { 0.0 }, key: t.key, up_m: 30.0 + over(t.people as f64, eye.far, eye.tip), lie: None });
    }
    if eye.far < VILLAGES_FROM_M {
        for (id, v) in sight.board.villages_alive() {
            if (v.people as f64) < eye.far as f64 / 1000.0 * VILLAGE_A_KM || v.people == 0 { continue; }
            let (x, y) = v.at.m();
            // After all towns, and before the works.
            names.push(Name { at: [x, y], text: &v.name, of: Thing::Village(id), weight: 0.9 + (v.people as f64 / 100_000.0).min(0.09), key: v.key, up_m: 30.0, lie: None });
        }
    }
    if eye.far < WORKS_FROM_M {
        for (id, w) in sight.board.works.iter() {
            let Some(site) = w.site.and_then(|s| land.sites.get(s)) else { continue };
            if w.state == WorksState::Gone || site.gone.is_some() || w.name.is_empty() { continue; }
            let (x, y) = site.edge.middle().m();
            // Always after the towns.
            names.push(Name { at: [x, y], text: &w.name, of: Thing::Works(id), weight: (w.hands as f64 / 10_000.0).min(0.85), key: w.key, up_m: 45.0, lie: None });
        }
    }
    of_the_land(land, eye, &watch, &mut names);
    // In steps of a tenth, so that two towns of one size do not change places every month.
    let step = |n: &Name| if n.lie.is_some() { (n.weight * 10_000.0) as i64 - 10_000 } else { (maths::ln(n.weight.max(1.0e-6)) * 10.0).round() as i64 * 100 };
    names.sort_by_cached_key(|n| (std::cmp::Reverse(step(n)), n.key));
    let largest = names.first().map_or(1.0, |n| n.weight).max(1.0);

    let mut boxes: Vec<[f64; 4]> = Vec::new();
    let mut out = Vec::new();
    let mut of_land = 0;
    for n in names {
        if out.len() >= MOST { break; }
        if n.lie.is_some() && of_land >= MOST_OF_LAND { continue; }
        if !is_there(n.at) { continue; }
        let from_m = match n.of { Thing::Works(_) => WORKS_FROM_M, Thing::Village(_) => VILLAGES_FROM_M, _ => f64::INFINITY };
        // A region has thousands of works and villages, and to ask how high each lies would take
        // longer than all the rest of the picture.
        if (n.at[0] - aim.stands.x).hypot(n.at[1] - aim.stands.z) > from_m * aim.slant() { continue; }
        let ground = ground_m(land, n.at) + n.up_m / hills;
        let Some((w, deep)) = aim.on_window(dvec3(n.at[0], ground * hills, n.at[1])) else { continue };
        if !(-0.02..=1.02).contains(&w[0]) || !(-0.02..=1.02).contains(&w[1]) { continue; }
        if deep > from_m { continue; }
        // Places on the window in heights of it, so that a wide window holds more names.
        let (x, y) = (w[0] * eye.shape.max(0.1) as f64, w[1]);
        // The name of a city is written larger.
        let size = 0.85 + 0.45 * maths::sqrt((n.weight / largest).clamp(0.0, 1.0));
        let half = n.text.chars().count() as f64 * LETTER * size / 2.0 + 0.008;
        let own = [x - half, y - LINE * size, x + half, y + LINE * size * 0.4];
        if boxes.iter().any(|b| own[0] < b[2] && b[0] < own[2] && own[1] < b[3] && b[1] < own[3]) { continue; }
        // On a mountain that stands before it a name would tell something untrue.
        if is_behind_land(land, &aim, dvec3(n.at[0], ground * hills, n.at[1]), hills, &is_there) { continue; }
        let Some(of) = thing_there(land, &n) else { continue };
        boxes.push(own);
        if n.lie.is_some() { of_land += 1; }
        out.push(Label { at: [n.at[0], n.at[1], ground], text: n.text.to_string(), of, weight: (n.weight / largest).clamp(0.0, 1.0) as f32, under: None, lie: n.lie });
    }
    out
}
