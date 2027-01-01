//! Puts views over the land: each by itself, then all of them in the one order in which
//! they stay readable.
//!
//! Only one view colours the ground, because two colours mix into a third that means
//! nothing. When a second one is put on, the first goes. A view that only helps itself to
//! a tint (market areas, owners) keeps its borders and gives up the tint as soon as a view
//! that needs the ground is there.

use crate::colour::{self, Inks, Shades, solid};
use crate::numbers::{Numbers, can_change, shown};
use crate::{Asked, Chosen, Drawn, KeyCard, ViewId, ends, ground, key};
use base::*;
use board::Thing;
use record::{At, Over, Scale};
use scene::{Colour, Disc, FlowLine, Layer};

/// One view laid out: what is drawn, its key, and the number each town has in it.
pub(crate) struct Laid {
    pub layers: Vec<Layer>,
    pub key: KeyCard,
    pub towns: Vec<(TownId, f32)>,
}

impl Laid {
    pub fn nothing(asked: &Asked) -> Laid {
        let mut key = key::bare(asked);
        key.empty_because = Some(key::why_empty(asked));
        Laid { layers: Vec::new(), key, towns: Vec::new() }
    }
    pub fn new(asked: &Asked, layers: Vec<Layer>) -> Laid { Laid { layers, key: key::bare(asked), towns: Vec::new() } }
}

/// Points across for the largest disc, and the largest square of a works.
pub(crate) const LARGEST_DISC: f32 = 54.0;
pub(crate) const LARGEST_SQUARE: f32 = 26.0;
/// Points a line is wide where the most passes, and the thinnest that is still drawn.
pub(crate) const WIDEST: f32 = 13.0;
pub(crate) const THINNEST: f32 = 0.6;

// ---------------------------------------------------------------- one view

/// A view by itself.
pub(crate) fn one(asked: &Asked) -> Laid {
    if key::still_needs(asked).is_some() { return Laid::nothing(asked); }
    let view = asked.view();
    // Change is always drawn plainly: the same places, coloured by what became of them.
    let changes = asked.since().is_some() || (asked.chosen.against && can_change(view));
    match view.hooks.whole {
        Some(whole) if !changes => whole(asked),
        _ => plain(asked, view.drawn),
    }
}

/// A view that is a number at every place: a colour on the ground, a disc, a line of its
/// own width.
pub(crate) fn plain(asked: &Asked, drawn: Drawn) -> Laid {
    let view = asked.view();
    let Some(shown) = shown(asked, view) else { return Laid::nothing(asked) };
    let level = &shown.level;
    if asked.chosen.against && shown.change.is_none() {
        let mut laid = Laid::nothing(asked);
        laid.key.empty_because = Some(Said::new("view.empty.no_other"));
        return laid;
    }
    let changed = shown.change.is_some();
    let colours = shown.numbers();
    if colours.at.is_empty() { return Laid::nothing(asked); }

    let (ends, ratio, inks) = if changed {
        (ends::of_change(colours, level.scale == Scale::Ratio), false, Inks::Trend)
    } else {
        let Some((e, ratio)) = ends::ends(asked, view, level) else { return Laid::nothing(asked) };
        (e, ratio, view.hooks.inks)
    };
    let shades = Shades::new(inks, ends, ratio);

    let mut key = key::bare(asked);
    key.sizes = level.unit;
    key::scale(&mut key, &shades, ends, ratio, colours.unit);
    if inks == Inks::Sides || changed { key.middle = Some(key::middle(view, colours.unit, changed, asked.chosen.against)); }
    if !changed && matches!(inks, Inks::Amount(_)) && colours.unit != Unit::Year { key.ratio = Some(ratio); }
    key.by_years = !changed && ends::by_years(view);
    if changed {
        key.movers = key::movers(asked, colours);
        // The two inks for ground that was begun or given up are only told of when there are.
        let any = |v: f32| colours.at.iter().any(|a| a.1 == v);
        if any(f32::INFINITY) { key.kinds.push((Said::new("view.kind.newly_used"), colour::saffron(1.0))); }
        if any(f32::NEG_INFINITY) { key.kinds.push((Said::new("view.kind.given_up"), colour::charcoal(1.0))); }
    }

    let as_discs = matches!(drawn, Drawn::Discs | Drawn::Arcs | Drawn::Squares) && level.over != Over::Tracts && level.over != Over::Links;
    let layers = if level.over == Over::Links {
        lines(asked, level, colours, &shades, &mut key)
    } else if level.over == Over::Works {
        marks(asked, level, colours, &shades, &mut key)
    } else if as_discs {
        vec![Layer::Discs { discs: discs(asked, level, colours, &shades, &mut key) }]
    } else {
        let values = shown.ground(asked);
        if values.iter().all(|v| v.is_nan()) { return Laid::nothing(asked); }
        let spotted = colours.over == Over::Tracts && !changed;
        let evened;
        let values = if spotted { evened = ground::from_afar(asked, values); &evened[..] } else { values };
        vec![if asked.chosen.lines { contours(values.to_vec(), &key) } else { ground_layer(values, &shades, ground::soft(colours.over)) }]
    };
    Laid { layers, key, towns: ground::by_town(asked, colours) }
}

pub(crate) fn ground_layer(values: &[f32], shades: &Shades, soft_m: f32) -> Layer {
    Layer::Ground { by_tract: values.iter().map(|v| shades.of(*v)).collect(), soft_m }
}

/// Lines of equal value at the round figures of the key.
fn contours(values: Vec<f32>, key: &KeyCard) -> Layer {
    Layer::Contours { by_tract: values, steps: key.steps.clone(), colour: colour::charcoal(0.75) }
}

/// A disc at each town, its area as large as the number.
fn discs(asked: &Asked, level: &Numbers, colours: &Numbers, shades: &Shades, key: &mut KeyCard) -> Vec<Disc> {
    let rows: Vec<(TownId, f32)> = level.towns().filter(|(_, v)| v.abs() > 0.0).collect();
    let top = top_of(rows.iter().map(|r| r.1.abs()), 3);
    key.discs = key::sizes(top, |v| across(v, top, LARGEST_DISC));
    rows.into_iter()
        .filter_map(|(t, v)| {
            let at = asked.sight.board.towns.get(t)?.middle;
            let c = colours.at.binary_search_by(|a| crate::numbers::town_of(a.0).cmp(&Some(t))).ok().map(|i| colours.at[i].1).unwrap_or(f32::NAN);
            let ink = if c.is_nan() { colour::charcoal(0.35) } else { solid(shades.of(c), 0.86) };
            Some(Disc { at, across: across(v.abs(), top, LARGEST_DISC), square: false, ring: false, colour: ink, of: Some(Thing::Town(t)) })
        })
        .filter(|d| d.across >= 1.5)
        .collect()
}

/// A square at each works.
fn marks(asked: &Asked, level: &Numbers, colours: &Numbers, shades: &Shades, key: &mut KeyCard) -> Vec<Layer> {
    let top = top_of(level.at.iter().map(|a| a.1.abs()), 5);
    key.discs = key::sizes(top, |v| across(v, top, LARGEST_SQUARE));
    let discs = level
        .at
        .iter()
        .filter_map(|(at, v)| {
            let At::Works(w) = at else { return None };
            let spot = works_at(asked, *w)?;
            let ink = colours.get(*at).map_or(colour::charcoal(0.35), |c| shades.mark(c));
            Some(Disc { at: spot, across: across(v.abs(), top, LARGEST_SQUARE).max(2.5), square: true, ring: false, colour: ink, of: Some(Thing::Works(*w)) })
        })
        .collect();
    vec![Layer::Discs { discs }]
}

/// Where a works stands: on its own ground, or in its town if it is too small for any.
pub(crate) fn works_at(asked: &Asked, works: WorksId) -> Option<Spot> {
    let line = asked.sight.board.works.get(works)?;
    match line.site.and_then(|s| asked.sight.land.sites.get(s)) {
        Some(site) => Some(site.edge.middle()),
        None => asked.sight.board.towns.get(line.town).map(|t| t.middle),
    }
}

/// A line along each way: as wide as its number, coloured by it or by its change.
fn lines(asked: &Asked, level: &Numbers, colours: &Numbers, shades: &Shades, key: &mut KeyCard) -> Vec<Layer> {
    let ways = &asked.sight.ways;
    let top = top_of(level.at.iter().map(|a| a.1.abs()), 12);
    let closer = nearness(asked);
    key.widths = key::sizes(top, |v| wide(v, top, closer));
    let lines = level
        .at
        .iter()
        .filter_map(|(at, v)| {
            let At::Link(id) = at else { return None };
            let link = ways.links.get(*id)?;
            let w = wide(v.abs(), top, closer);
            if w < THINNEST { return None; }
            let ink = colours.get(*at).map_or(colour::charcoal(0.5), |c| shades.mark(c));
            Some(FlowLine { line: thinned(&link.line.0, asked.metres_a_point), wide: [w, w], colour: ink, moving: false, arc: false, of: Some(Thing::Link(*id)) })
        })
        .collect();
    vec![Layer::Flows { lines }]
}

// ---------------------------------------------------------------- sizes

/// What the largest size stands for: the mean of the few largest. It moves as they do and
/// never steps.
pub(crate) fn top_of(values: impl Iterator<Item = f32>, few: usize) -> f32 {
    let mut v: Vec<f32> = values.filter(|v| v.is_finite() && *v > 0.0).collect();
    if v.is_empty() { return 1.0; }
    v.sort_unstable_by(|a, b| b.total_cmp(a));
    v.truncate(few.max(1));
    v.iter().sum::<f32>() / v.len() as f32
}

/// Points across: the area of a disc goes with the number.
pub(crate) fn across(v: f32, top: f32, largest: f32) -> f32 { largest * (v / top).max(0.0).sqrt().min(1.6) }

/// How much wider lines are drawn when one looks closer, so that small roads show their
/// load too once there is room for them. 1 from where a region fills the window.
pub(crate) fn nearness(asked: &Asked) -> f32 { (300.0 / asked.metres_a_point.max(1.0) as f32).sqrt().clamp(1.0, 3.5) }

/// Points wide. A line is as wide as what passes, up to a width at which it would hide the
/// land beside it.
pub(crate) fn wide(v: f32, top: f32, closer: f32) -> f32 { (WIDEST * closer * v / top).min(WIDEST * 1.6) }

/// Leaves out corners nobody could see from here.
pub(crate) fn thinned(line: &[Spot], metres_a_point: f64) -> Vec<Spot> {
    let least = metres_a_point * 1.5;
    let Some((first, rest)) = line.split_first() else { return Vec::new() };
    let mut out = vec![*first];
    for (i, s) in rest.iter().enumerate() {
        if i + 1 == rest.len() || out[out.len() - 1].far(*s) >= least { out.push(*s); }
    }
    out
}

// ---------------------------------------------------------------- all of them

/// The order over the land, from below upwards.
fn rank(layer: &Layer) -> u8 {
    match layer {
        Layer::Pale { .. } => 0,
        Layer::Ground { .. } => 1,
        Layer::Contours { .. } => 2,
        Layer::Hatch { .. } => 3,
        Layer::Borders { .. } => 4,
        Layer::Flows { .. } => 5,
        Layer::Discs { .. } => 6,
        Layer::Figures { .. } => 7,
        Layer::Parted { .. } => 8,
    }
}

pub(crate) fn lay(asked: &[Asked]) -> (Vec<Layer>, Vec<KeyCard>) {
    let mut laid: Vec<Laid> = asked.iter().map(one).collect();
    // Iron and coal on the move at once: the second good has an ink of its own.
    for i in 1..asked.len() {
        if asked[..i].iter().any(|a| a.chosen.view == asked[i].chosen.view) { second_ink(&mut laid[i]); }
    }
    let colours_ground = |a: &Asked| class(a.view().drawn, a.chosen.lines) == Class::Ground;
    // Who has the ground: the last of the views that are there to colour it.
    let has_it = asked.iter().rposition(colours_ground);
    let mut layers: Vec<Layer> = Vec::new();
    let mut tinted = false;
    for (i, l) in laid.iter_mut().enumerate().rev() {
        let mine = has_it.is_none_or(|h| h == i);
        l.layers.retain(|layer| match layer {
            Layer::Ground { .. } => {
                let keep = mine && !tinted;
                tinted |= keep;
                keep
            }
            _ => true,
        });
    }
    // The land grows pale behind whatever is laid over it, unless the player chose how it
    // is to look. Behind lines and discs more than behind a colour, which hides it already.
    let chose_land = asked.iter().any(|a| a.view().drawn == Drawn::Land);
    if !chose_land && laid.iter().any(|l| !l.layers.is_empty()) {
        layers.push(Layer::Pale { much: if tinted { 0.55 } else { 0.7 }, relief: false });
    }
    // One number under each name: that of the view put on last which has one for towns.
    if let Some(l) = laid.iter().rev().find(|l| !l.towns.is_empty()) {
        let towns: Vec<(TownId, f32)> = l.towns.iter().copied().filter(|t| t.1.is_finite()).collect();
        // All of a map in one measure, or 684 kg would look more than 2.3 t: in kilograms where the key has them for the largest of them.
        let kilos = matches!(l.key.unit, Unit::Tonnes | Unit::TonnesAYear) && towns.iter().all(|t| t.1.abs() < 0.95);
        let figures = towns.into_iter().map(|(t, v)| (t, figure(v, l.key.unit, l.key.middle.is_some(), kilos))).collect();
        layers.push(Layer::Figures { figures });
    }
    let keys = laid
        .into_iter()
        .map(|l| {
            layers.extend(l.layers);
            l.key
        })
        .collect();
    layers.sort_by_key(rank);
    (layers, keys)
}

/// Gives the lines and discs of a view another ink, and leaves them as solid as they were.
fn second_ink(l: &mut Laid) {
    let other = |c: &mut Colour| *c = colour::second(c[3]);
    for layer in &mut l.layers {
        match layer {
            Layer::Flows { lines } => lines.iter_mut().for_each(|f| other(&mut f.colour)),
            Layer::Discs { discs } => discs.iter_mut().for_each(|d| other(&mut d.colour)),
            _ => {}
        }
    }
    l.key.kinds.iter_mut().for_each(|k| other(&mut k.1));
}

pub(crate) fn beside(left: &[Asked], right: &[Asked], at: f32) -> (Vec<Layer>, Vec<KeyCard>, Vec<KeyCard>) {
    let (mut a, mut left_keys) = lay(left);
    let (mut b, mut right_keys) = lay(right);
    // The same view on both sides is brought to one scale: the wider of the two.
    for (i, (x, y)) in left.iter().zip(right).enumerate() {
        if x.chosen.view != y.chosen.view { continue; }
        let (Some(e), Some(f)) = (left_keys[i].ends, right_keys[i].ends) else { continue };
        let ends = (e.0.min(f.0), e.1.max(f.1));
        for (asked, layers, key) in [(x, &mut a, &mut left_keys[i]), (y, &mut b, &mut right_keys[i])] {
            on_scale(asked, ends, layers, key);
        }
    }
    (vec![Layer::Parted { at, left: a, right: b }], left_keys, right_keys)
}

/// Colours the ground of a view afresh by two ends given from outside.
pub(crate) fn on_scale(asked: &Asked, ends: (f32, f32), layers: &mut [Layer], key: &mut KeyCard) {
    let drawn_whole = asked.view().hooks.whole.is_some() && key.since.is_none();
    if drawn_whole || class(asked.view().drawn, asked.chosen.lines) != Class::Ground { return; }
    let Some(shown) = shown(asked, asked.view()) else { return };
    let inks = if shown.change.is_some() { Inks::Trend } else { asked.view().hooks.inks };
    let ratio = key.ratio.unwrap_or(false) || (inks == Inks::Sides && ends::middle(&shown.level) > 0.0);
    let shades = Shades::new(inks, ends, ratio);
    let values = shown.ground(asked);
    for l in layers.iter_mut() {
        if let Layer::Ground { by_tract, .. } = l { *by_tract = values.iter().map(|v| shades.of(*v)).collect(); }
    }
    let unit = key.unit;
    key::scale(key, &shades, ends, ratio, unit);
}

/// Places of which there are only so many: the table under "Laying one over another".
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class { Land, Ground, Contours, Hatch, Borders, Flows, Discs, Figures }

fn class(drawn: Drawn, lines: bool) -> Class {
    match drawn {
        Drawn::Land => Class::Land,
        Drawn::Ground if lines => Class::Contours,
        Drawn::Ground => Class::Ground,
        Drawn::Contours => Class::Contours,
        Drawn::Hatch => Class::Hatch,
        Drawn::Borders => Class::Borders,
        Drawn::Flows | Drawn::Arcs => Class::Flows,
        Drawn::Discs | Drawn::Squares => Class::Discs,
        Drawn::Figures => Class::Figures,
    }
}

/// The oldest of a kind goes first, so that the player can put views on one after another
/// without taking any off.
pub(crate) fn gives_way(on: &[Chosen], new: ViewId) -> Vec<usize> {
    let class_of = |c: &Chosen| class(c.view.view().drawn, c.lines);
    let coming = class(new.view().drawn, false);
    let room = match coming {
        Class::Flows | Class::Discs => 2,
        _ => 1,
    };
    let there: Vec<usize> = on.iter().enumerate().filter(|(_, c)| class_of(c) == coming).map(|(i, _)| i).collect();
    let too_many = (there.len() + 1).saturating_sub(room);
    there.into_iter().take(too_many).collect()
}

/// A number short enough to stand under a name. The card has the exact one. Tonnes are written as they are, or as `kilos`.
pub(crate) fn figure(v: f32, unit: Unit, two_sided: bool, kilos: bool) -> String {
    let (times, unit) = unit.written();
    let v = v * times as f32;
    let sign = if v < 0.0 { "\u{2212}" } else if two_sided && v > 0.0 && unit != Unit::Ratio { "+" } else { "" };
    let a = v.abs();
    if matches!(unit, Unit::Share | Unit::ShareAYear) {
        let p = a * 100.0;
        if p > 0.0 && p < 0.05 { return format!("{sign}<0.1%"); }
        return if p < 9.95 { format!("{sign}{p:.1}%") } else { format!("{sign}{p:.0}%") };
    }
    if unit == Unit::Year { return format!("{v:.0}"); }
    // A wage in 1750 is less than a penny an hour.
    if unit == Unit::PoundsAnHour && a > 0.0 && a < 0.0995 { return if a < 0.0095 { format!("{sign}{:.2}p", a * 100.0) } else { format!("{sign}{:.1}p", a * 100.0) }; }
    let a = if kilos { a * 1e3 } else { a };
    let money = matches!(unit, Unit::Pounds | Unit::PoundsAYear | Unit::PoundsEach | Unit::PoundsATonneKm | Unit::PoundsATonne | Unit::PoundsACubicMetre | Unit::PoundsAThousandCubicMetres | Unit::PoundsAnHour | Unit::PoundsAHead | Unit::PoundsAHectare | Unit::PoundsASquareKm);
    let n = if a >= 9.995e8 {
        format!("{:.1}bn", a / 1e9)
    } else if a >= 9.995e5 {
        format!("{:.1}M", a / 1e6)
    } else if a >= 9_950.0 {
        format!("{:.0}k", a / 1e3)
    } else if a >= 999.5 {
        let whole = a.round() as u32;
        format!("{},{:03}", whole / 1000, whole % 1000)
    } else if a >= 100.0 {
        format!("{a:.0}")
    } else if money || (a < 1.0 && a > 0.0) {
        // Pence count in 1750, when a day's wage is a shilling.
        // However little it is, two of its figures are shown: towns that all say 0.001 say nothing.
        if a < 0.0095 && a > 0.0 { format!("{a:.0$}", (1.0 - a.log10().floor()) as usize) } else if a < 0.095 { format!("{a:.3}") } else { format!("{a:.2}") }
    } else if a < 9.95 && a.fract() != 0.0 {
        format!("{a:.1}")
    } else {
        format!("{a:.0}")
    };
    // These signs are the same in every language that the game may come to speak.
    let behind = match unit {
        Unit::Tonnes | Unit::TonnesAYear => if kilos { " kg" } else { " t" },
        Unit::CubicMetres | Unit::CubicMetresAYear => " m³",
        Unit::SquareKm => " km²",
        Unit::Hectares => " ha",
        Unit::Metres => " m",
        Unit::Kilometres => " km",
        Unit::Millimetres => " mm",
        Unit::Hours => " h",
        Unit::Degrees => " °C",
        Unit::Kilowatts => " kW",
        _ => "",
    };
    format!("{sign}{}{n}{behind}", if money { "£" } else { "" })
}

/// The ink of a mark that stands for less or for more.
pub(crate) fn side_ink(v: f32, solid: f32) -> Colour { if v < 0.0 { colour::red_side(solid) } else { colour::blue_side(solid) } }

#[cfg(test)]
mod tests {
    use super::*;

    /// Six towns of 1752 all said 0.001 t of glass, over six different blues.
    #[test]
    fn a_label_is_never_all_noughts() {
        assert_eq!(figure(0.00053, Unit::TonnesAYear, false, true), "0.53 kg");
        assert_eq!(figure(0.0016, Unit::TonnesAYear, false, true), "1.6 kg");
        assert_eq!(figure(0.587, Unit::TonnesAYear, false, true), "587 kg");
        assert_eq!(figure(0.684, Unit::TonnesAYear, false, false), "0.68 t");
        assert_eq!(figure(1_504.0, Unit::TonnesAYear, false, false), "1,504 t");
        assert_eq!(figure(0.00042, Unit::PoundsEach, false, false), "£0.00042");
        assert_eq!(figure(0.06, Unit::PoundsEach, false, false), "£0.060");
        assert_eq!(figure(-0.00031, Unit::OfGoodAYear, true, false), "\u{2212}0.00031");
        assert_eq!(figure(0.0002, Unit::Share, false, false), "<0.1%");
    }

    /// Near by two lines of a key were cut to the same width and stood for 200 and for 50 cubic metres a second.
    #[test]
    fn no_two_sizes_of_a_key_are_alike() {
        for closer in [1.0, 2.0, 3.5] {
            for top in [1.0, 87.0, 640.0, 23_000.0] {
                let w = key::sizes(top, |v| wide(v, top, closer));
                assert!(w[0].0 > w[1].0 && w[1].0 > w[2].0 && w[0].1 > w[1].1 && w[1].1 > w[2].1, "{w:?}");
            }
        }
    }
}
