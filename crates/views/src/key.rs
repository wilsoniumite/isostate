//! The card beside a view: its unit, its range with round figures, what its middle is, its
//! kinds, the largest movers, and why it is empty when it is.

use crate::colour::Shades;
use crate::numbers::Numbers;
use crate::{Asked, KeyCard, Needs, View, ground};
use base::*;
use board::Thing;

/// A key with nothing on it yet.
pub(crate) fn bare(asked: &Asked) -> KeyCard {
    KeyCard {
        view: asked.chosen.view,
        unit: Unit::Count,
        ends: None,
        middle: None,
        steps: Vec::new(),
        bar: Vec::new(),
        kinds: Vec::new(),
        shown: None,
        movers: Vec::new(),
        empty_because: None,
        day: asked.day,
        since: asked.since(),
        ratio: None,
        by_years: false,
        widths: Vec::new(),
        discs: Vec::new(),
        sizes: Unit::Count,
    }
}

/// The scale of a key: round figures at its ends, and the colours that the map has between them.
pub(crate) fn scale(key: &mut KeyCard, shades: &Shades, ends: (f32, f32), ratio: bool, unit: Unit) {
    key.unit = unit;
    // Years are said as they are: 1787 and not 1800.
    key.steps = if unit == Unit::Year { years(ends) } else { round_steps(ends, ratio) };
    // Each of a few years has a colour of its own. Everything else goes evenly from the palest to the darkest that there is on the land.
    key.bar = if unit == Unit::Year { key.steps.iter().map(|v| shades.of(*v)).collect() } else { shades.bar() };
    key.ends = Some(round_ends(ends, ratio, unit));
}

/// The figures at the two ends. A millionth of a tree, where the other end of an even scale is at 240, is none.
pub(crate) fn round_ends((lo, hi): (f32, f32), ratio: bool, unit: Unit) -> (f32, f32) {
    if unit == Unit::Year { return (lo.round(), hi.round()); }
    let lo = if !ratio && lo > 0.0 && lo < hi / 100.0 { 0.0 } else { lo };
    (round_to(lo, 2, false), round_to(hi, 2, true))
}

/// What the middle of a scale with two sides stands for.
pub(crate) fn middle(view: &View, unit: Unit, changed: bool, against: bool) -> (f32, Said) {
    let word: &'static str = if against {
        "view.middle.alike"
    } else if changed {
        "view.middle.unchanged"
    } else {
        match view.key {
            "price_over_cost" => "view.middle.price_is_cost",
            "harvest" => "view.middle.usual_year",
            "surplus" => "view.middle.enough",
            "tax" => "view.middle.gets_as_much",
            _ => "view.middle.none",
        }
    };
    // Beside another number the middle is "as much"; change is counted from nought.
    let at = if unit == Unit::Ratio && !changed && !against { 1.0 } else { 0.0 };
    (at, Said::new(word))
}

/// The three places that rose and the three that fell the most. They are always towns,
/// because only towns have a name one can go by: a tract speaks for the town it sells in.
pub(crate) fn movers(asked: &Asked, change: &Numbers) -> Vec<(Thing, f32)> {
    let mut all: Vec<(TownId, f32)> = ground::by_town(asked, change).into_iter().filter(|(t, _)| asked.sight.board.towns.get(*t).is_some_and(|l| l.gone.is_none())).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let rose = all.iter().take(3).filter(|a| a.1 > 0.0);
    let fell = all.iter().rev().take(3).filter(|a| a.1 < 0.0);
    rose.chain(fell).map(|(t, v)| (Thing::Town(*t), *v)).collect()
}

/// What is still to be chosen before a view can draw anything.
pub(crate) fn still_needs(asked: &Asked) -> Option<Said> {
    let c = asked.chosen;
    let lacks = match asked.view().needs {
        Needs::Good => c.ware.is_none().then_some("view.empty.pick_good"),
        Needs::Idea => c.idea.is_none().then_some("view.empty.pick_idea"),
        Needs::Town => c.town.is_none().then_some("view.empty.pick_town"),
        Needs::GoodAndTown if c.ware.is_none() => Some("view.empty.pick_good"),
        Needs::GoodAndTown => c.town.is_none().then_some("view.empty.pick_town"),
        Needs::WayKind => c.way_kind.is_none().then_some("view.empty.pick_way"),
        Needs::GroupOfPeople => c.lives_on.is_none().then_some("view.empty.pick_group"),
        Needs::Nothing => None,
    };
    lacks.map(Said::new)
}

/// Why there is nothing on the map. For a good it is worth looking closer: nobody sells
/// it, nobody makes it, nobody knows how, or the ground does not hold it. Its name stands
/// above in the key, and a name fits into no such sentence: nobody makes smartphone.
pub(crate) fn why_empty(asked: &Asked) -> Said {
    if let Some(lacks) = still_needs(asked) { return lacks; }
    let plain = Said::new(asked.view().hooks.empty);
    let (sight, all) = (asked.sight, &asked.sight.facts);
    if let Some(good) = asked.good() {
        let made = |r: &RecipeId| all.recipes.get(*r).filter(|r| !r.forbidden);
        let ways: Vec<_> = all.find.made_by.get(good).into_iter().flatten().filter_map(made).collect();
        let grown = all.crops.iter().any(|c| c.1.gives.iter().any(|g| g.0 == good)) || all.herds.iter().any(|h| h.1.good == good || h.1.gives.iter().chain(&h.1.killed).any(|g| g.0 == good));
        if ways.is_empty() && !grown { return Said::new("view.empty.no_way"); }
        let known = |r: &&facts::Recipe| sight.board.towns_alive().any(|(t, _)| r.knows.iter().all(|i| sight.board.knows(t, *i)));
        let ways: Vec<_> = ways.into_iter().filter(known).collect();
        if ways.is_empty() && !grown { return Said::new("view.empty.nobody_knows"); }
        // Every way that is known digs for something nobody has found.
        let found = |ore: OreId| sight.board.lodes.iter().any(|(b, l)| l.found.is_some() && sight.land.beds.get(b).is_some_and(|b| b.bed.ore == ore));
        if !grown && ways.iter().all(|r| r.digs.is_some_and(|o| !found(o))) { return Said::new("view.empty.not_found"); }
    }
    plain
}

// ---------------------------------------------------------------- round figures

/// To so many figures that count, down or up.
pub(crate) fn round_to(v: f32, figures: i32, up: bool) -> f32 {
    if v == 0.0 || !v.is_finite() { return v; }
    let v = v as f64;
    let one = maths::pow(10.0, maths::log10(v.abs()).floor() + (1 - figures) as f64);
    // A hair is allowed for, or 0.3 would be rounded up to 0.31.
    let n = v / one;
    (if up { (n - 1e-4).ceil() } else { (n + 1e-4).floor() } * one) as f32
}

/// Between four and eight round figures inside two ends.
pub(crate) fn round_steps((lo, hi): (f32, f32), ratio: bool) -> Vec<f32> {
    if !(lo.is_finite() && hi.is_finite()) || hi <= lo { return vec![lo]; }
    if ratio && lo > 0.0 && hi / lo >= 4.0 {
        let tens = (lo.log10().floor() as i32)..=(hi.log10().ceil() as i32);
        // One, two, five and ten; or only the tens where there would be too many.
        for of in [&[1.0f32, 2.0, 5.0][..], &[1.0, 3.0], &[1.0]] {
            let all: Vec<f32> = tens.clone().flat_map(|t| of.iter().map(move |n| n * 10f32.powi(t))).filter(|v| *v >= lo * 0.999 && *v <= hi * 1.001).collect();
            if all.len() <= 8 { return all; }
        }
    }
    let step = nice((hi - lo) / 5.0);
    let first = (lo / step - 1e-3).ceil() as i64;
    (0..9).map(|i| (first + i) as f32 * step).take_while(|v| *v <= hi + step * 1e-3).collect()
}

fn years((lo, hi): (f32, f32)) -> Vec<f32> {
    let (a, b) = (lo.round() as i32, hi.round() as i32);
    let step = [1, 2, 5, 10, 20, 25, 50, 100].into_iter().find(|s| (b - a) / s <= 7).unwrap_or(100);
    let mut all = vec![a as f32];
    all.extend((a + 1..b).filter(|y| y % step == 0).map(|y| y as f32));
    if b > a { all.push(b as f32); }
    all
}

/// The next of 1, 2, 2.5, 5 and 10 times a power of ten.
pub(crate) fn nice(v: f32) -> f32 {
    if v <= 0.0 || !v.is_finite() { return 1.0; }
    let ten = 10f32.powf(v.log10().floor());
    [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|n| n * ten).find(|n| *n >= v * 0.999).unwrap_or(10.0 * ten)
}

/// Three round figures from large to small, each with the size that it has on the land: what a width or a disc stands for. Near by the
/// widest lines are all cut to one width, and two figures of the same width can neither of them be read. So the largest is the most
/// there is, or the least that is as wide as anything gets.
pub(crate) fn sizes(top: f32, of: impl Fn(f32) -> f32) -> Vec<(f32, f32)> {
    let mut cut = top;
    while cut > 0.0 && of(cut * 0.95) >= of(top) { cut *= 0.95; }
    let most = Some(round_to(cut, 1, true)).filter(|m| cut < top && *m <= top).unwrap_or(round_to(top, 1, false));
    [most, nice(most / 4.0).min(most / 2.0), nice(most / 20.0)].map(|v| (of(v), v)).to_vec()
}
