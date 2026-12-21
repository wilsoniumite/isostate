//! The graph on the timeline (docs/designs/map-views.md, "The graph lives on
//! the timeline"). While a map view is on, the timeline grows upward into a
//! strip of graph. It shares the timeline's years: year `i` stands across at
//! `i / last` of both, so the knob is one line through them.
//!
//! It draws the stack's first measure (the Colour row's, or else the lowest
//! row's) over the years played:
//!
//! - at the square or town under the pointer, once it has rested a quarter
//!   of a second;
//! - at the trail's place, held: the town or square clicked, or an area drawn
//!   with Shift and a drag, which is the place until it is cleared;
//! - at up to four pinned places, each a line and a numbered mark on the map;
//! - for the whole region, faintly, so every place is read against it.
//!
//! An area's figure, and the region's, is the sum of what lies in it for a
//! total, and for a rate the mean: of its towns weighted by their people, or
//! of its squares, each a square of ground. The strip's tooltip says which.
//!
//! Resting on a square also puts a tag by the pointer with the figures of the
//! Colour and Contours rows there: "Coal £0.41 · Reach 12 km".
//!
//! The strip holds time too (map-views.md, "Time"): the year a change is
//! counted since stands on it as a line (set with Shift and a click on the
//! timeline), and a drag along it chooses a span, which Play plays at 2, 5 or
//! 10 years a second, round and round. While a span plays the base is paper
//! and no year's scenery is built, so no houses of one year stand under the
//! figures of another; stopped, the year's scenery comes.
//!
//! The lines are painted into an image on the CPU (chart.rs `plot_strip`),
//! again only when one of them changes; a town's 150 years are 150 reads.
//! The region's line, a read of every square in every year, is kept until
//! its measure or the years change.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

use crate::chart;
use crate::meshkit::Builder;
use crate::overlay::{self, MapOverlay, Takes, M};
use crate::replay::Replay;
use crate::ui::{text, INK, MUTED};
use crate::{Data, MainCam, Pick, Picked, Timeline, UiFont};

/// The most places pinned at once.
pub const PINS: usize = 4;
/// How long the pointer rests on a place before the graph draws it, in seconds.
pub const REST: f32 = 0.25;
/// How tall the strip's plot is, in pixels.
const PLOT_H: f32 = 84.0;
/// The room over the plot for what its lines are.
const HEAD_H: f32 = 22.0;
/// How much room the strip takes over the timeline, the gap under it with it.
const STRIP_H: f32 = HEAD_H + PLOT_H + 6.0;

/// The speeds a span plays at, in years a second.
pub const PLAY_SPEEDS: [f32; 3] = [2.0, 5.0, 10.0];

/// A span of years chosen on the strip, and its playing.
#[derive(Resource, Debug)]
pub struct Play {
    /// the span, as the indices of its first and last years
    pub span: Option<(usize, usize)>,
    /// years a second while it plays; None while it stands
    pub rate: Option<f32>,
    /// the speed chosen, in years a second (`PLAY_SPEEDS`)
    pub speed: f32,
    /// when it began to play, in seconds, and from which year
    began: (f32, usize),
    /// a drag along the strip, from this year
    dragging: Option<usize>,
    /// how many years it has shown while playing, for a script's `print`
    pub shown: u64,
}

impl Default for Play {
    fn default() -> Play {
        Play { span: None, rate: None, speed: 10.0, began: (0.0, 0), dragging: None, shown: 0 }
    }
}

impl Play {
    pub fn playing(&self) -> bool {
        self.rate.is_some() && self.span.is_some()
    }

    /// Stopped where it stands: the year's scenery comes.
    pub fn stop(&mut self) {
        if self.rate.is_some() {
            self.rate = None;
        }
    }

    /// Played from its first year, at its speed, from the moment `now`.
    pub fn start(&mut self, now: f32) {
        if let Some((a, _)) = self.span {
            self.rate = Some(self.speed);
            self.began = (now, a);
        }
    }

    /// The year it shows at the moment `now`, round and round its span.
    pub fn year_at(&self, now: f32) -> Option<usize> {
        let ((a, b), rate) = (self.span?, self.rate?);
        let len = b.saturating_sub(a) + 1;
        let steps = ((now - self.began.0).max(0.0) * rate).floor() as usize;
        Some(a + (self.began.1.saturating_sub(a) + steps) % len)
    }
}

/// A place the graph follows.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Town(usize),
    Square(usize),
    Area(Area),
    Region,
}

/// An area drawn on the map: the corners dragged between, in the map's units (a square each),
/// and the squares whose middles lie inside, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub cells: Vec<usize>,
}

impl Area {
    pub fn of(r: &Replay, from: (f32, f32), to: (f32, f32)) -> Area {
        let (x0, x1) = (from.0.min(to.0), from.0.max(to.0));
        let (z0, z1) = (from.1.min(to.1), from.1.max(to.1));
        let mut cells = Vec::new();
        for y in 0..r.h {
            let zc = y as f32 + 0.5;
            if zc < z0 || zc > z1 {
                continue;
            }
            for x in 0..r.w {
                let xc = x as f32 + 0.5;
                if xc >= x0 && xc <= x1 {
                    cells.push(y * r.w + x);
                }
            }
        }
        Area { from, to, cells }
    }

    fn holds(&self, c: usize) -> bool {
        self.cells.binary_search(&c).is_ok()
    }
}

impl Place {
    /// The place a pick stands for: a town, or the square of a spot in the country or a pit.
    pub fn of_pick(p: Pick) -> Option<Place> {
        match p {
            Pick::Town(t) => Some(Place::Town(t)),
            Pick::Place { cell, .. } | Pick::Pit { cell, .. } => Some(Place::Square(cell)),
            Pick::Firm(_) => None,
        }
    }

    /// Its name on the strip.
    pub fn name(&self, r: &Replay) -> String {
        match self {
            Place::Town(t) => r.header.towns.get(*t).map_or("A town".to_string(), |t| t.name.clone()),
            Place::Square(c) => format!("Square {},{}", c % r.w, c / r.w),
            Place::Area(a) => format!("Area of {} squares", a.cells.len()),
            Place::Region => "Region".to_string(),
        }
    }

    /// Where it stands on the map, for its mark: a town's market square, a square's middle, an
    /// area's corner.
    fn spot(&self, data: &Data) -> Option<(f32, f32)> {
        match self {
            Place::Town(t) => data.r.header.towns.get(*t).and_then(|tw| data.cen.get(tw.node)).copied(),
            Place::Square(c) => data.cen.get(*c).copied(),
            Place::Area(a) => Some((a.from.0.min(a.to.0), a.from.1.min(a.to.1))),
            Place::Region => None,
        }
    }
}

/// Whether a town is standing in year `k`.
fn standing(r: &Replay, k: usize, t: usize) -> bool {
    r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0)
}

/// A measure's figure at a square in year `k`: its own where it has one, or else its market
/// town's.
pub fn square_value(r: &Replay, k: usize, m: M, which: usize, c: usize) -> Option<f32> {
    let row = m.row();
    if let Some(at) = row.at {
        return at(r, k, which, c);
    }
    let t = overlay::market(r, k, c)?;
    (row.town?)(r, k, which, t)
}

/// A measure's figure at a town in year `k`: its own, or its market square's.
pub fn town_value(r: &Replay, k: usize, m: M, which: usize, t: usize) -> Option<f32> {
    let row = m.row();
    if let Some(town) = row.town {
        return town(r, k, which, t);
    }
    let c = r.header.towns.get(t)?.node;
    (row.at?)(r, k, which, c)
}

/// Whether the graph can follow a measure: it has a figure at a town or a square, or the graph
/// reads one of its own from the year (`reading`).
pub fn follows(m: M) -> bool {
    m.row().at.is_some() || m.row().town.is_some() || reading(m).is_some()
}

/// What the graph reads of a measure whose map has no one figure at a square or a town to
/// follow: a year's figures at every square and every town, read in one pass, so that a place's
/// 150 years are 150 passes and not 150 for each of its squares. The line may be another figure
/// than the map's colours: Market areas colours each town's country, and its line is how large
/// that country is; Town growth colours ground by the year it joined, and its line is how much
/// town ground there is.
#[derive(Clone, Copy)]
pub struct Reading {
    /// every square's figure in year `k` (NaN where none) and every town's (NaN where it has none
    /// of its own, when a town reads its own square's)
    pub year: fn(&Replay, usize, usize) -> Option<(Vec<f32>, Vec<f32>)>,
    /// a square's figure alone in year `k`, where a town reads its own square's and the year's
    /// whole pass would cost a frame: the line of a town or a square is then read from it
    pub square: Option<fn(&Replay, usize, usize) -> Option<f32>>,
    /// whether an area's figure is the sum of its parts
    pub total: bool,
    pub unit: &'static str,
    pub tick: fn(f32) -> String,
    /// what the line is, the first words of the strip's tooltip
    pub says: &'static str,
}

/// The graph's own reading of the five views that have no figure at a square or a town.
pub fn reading(m: M) -> Option<Reading> {
    let km2 = |v: f32| crate::ui::thousands(v);
    Some(match m {
        M::AREAS => Reading { year: year_areas, square: None, total: true, unit: "km\u{00b2}", tick: km2, says: "The line is the land of each town's market area, and a square's is its market's." },
        M::GROWTH => Reading { year: year_town_ground, square: None, total: true, unit: "km\u{00b2}", tick: km2, says: "The line is the town ground: a town's own, a square's from the year it joined." },
        M::RESIDENTS => Reading { year: year_residents, square: None, total: true, unit: m.row().unit, tick: m.row().tick, says: "The line is the people living on town ground: on a square, or on all of a town's." },
        M::DEPOSITS => Reading { year: year_deposits, square: None, total: false, unit: "of the richest", tick: |v| format!("{:.0}%", v * 100.0), says: "The line is how rich the ground is, 100% the richest there could be; a town's is its market area's mean." },
        M::TRAFFIC => Reading { year: year_traffic, square: Some(through), total: true, unit: m.row().unit, tick: m.row().tick, says: "The line is what passed through each square in the year: half of what its eight ways carried, both ways together." },
        _ => return None,
    })
}

/// What the strip's line is called: the measure's term, or where the line counts a part of what
/// the term would say, that part. Residents colours the town ground, and its line is the people
/// living there, not every person of the region (an explorer, 21 December 2026, read "Residents,
/// Region" 988,832 as the region's 2.88 million).
fn line_term(m: M) -> &'static str {
    match m {
        M::RESIDENTS => "Residents of town ground",
        M::TRADE => "Received from other towns",
        M::MIGRATION => "Arrivals",
        _ => m.row().term,
    }
}

/// Why the graph draws no line for a measure, for its strip.
fn why_none(m: M) -> &'static str {
    match m {
        M::WORKS => "Works and pits are marks on the map, with no one figure at a place for the graph to follow.",
        _ => "What moves between towns has no one figure at a place for the graph to follow. A measure in the Colour row is drawn when one is on.",
    }
}

/// Whether a place's figure is the sum of its parts, as the graph counts it.
fn total(m: M) -> bool {
    reading(m).map_or(m.row().total, |rd| rd.total)
}

/// A figure as the strip's scale and tooltip write it, and its unit.
fn written(m: M, v: f32) -> String {
    match reading(m) {
        Some(rd) => (rd.tick)(v),
        None if m.row().money => overlay::coin(v),
        None => (m.row().tick)(v),
    }
}

fn unit(m: M) -> &'static str {
    reading(m).map_or(m.row().unit, |rd| rd.unit)
}

/// Market areas: the land of each town's market area, in km².
fn year_areas(r: &Replay, k: usize, _: usize) -> Option<(Vec<f32>, Vec<f32>)> {
    let mut towns = vec![0.0f32; r.header.towns.len()];
    let mut any = false;
    for c in (0..r.n).filter(|&c| overlay::land(r, c)) {
        if let Some(t) = overlay::market(r, k, c) {
            towns[t] += overlay::measure::SQUARE_KM2;
            any = true;
        }
    }
    // (a town with no market area has no figure, and reads none from its square)
    any.then(|| (vec![f32::NAN; r.n], towns.into_iter().map(|v| if v > 0.0 { v } else { f32::NAN }).collect()))
}

/// Town ground, in km²: a square's whole square from the year it joined its town, and a town's
/// the ground of its market area that has joined.
fn year_town_ground(r: &Replay, k: usize, _: usize) -> Option<(Vec<f32>, Vec<f32>)> {
    on_town_ground(r, k, |_| overlay::measure::SQUARE_KM2)
}

/// The residents of town ground: a square's, and the sum over a town's market area.
fn year_residents(r: &Replay, k: usize, _: usize) -> Option<(Vec<f32>, Vec<f32>)> {
    on_town_ground(r, k, |c| r.residents(k, c))
}

/// A figure on each square of town ground (nought on the rest of the land), and each town's sum
/// over its market area. None where the record does not keep the towns' ground.
fn on_town_ground(r: &Replay, k: usize, f: impl Fn(usize) -> f32) -> Option<(Vec<f32>, Vec<f32>)> {
    if !r.kept() || k >= r.filled.min(r.ny) {
        return None;
    }
    let mut cells = vec![f32::NAN; r.n];
    let mut towns = vec![0.0f32; r.header.towns.len()];
    for c in (0..r.n).filter(|&c| overlay::land(r, c)) {
        let v = if r.joined(k, c).is_some() { f(c) } else { 0.0 };
        cells[c] = v;
        if let Some(t) = overlay::market(r, k, c) {
            towns[t] += v;
        }
    }
    Some((cells, towns))
}

/// Deposits: how rich each square's ground is of the kind shown, and a town's the mean over its
/// market area.
fn year_deposits(r: &Replay, k: usize, which: usize) -> Option<(Vec<f32>, Vec<f32>)> {
    let g = overlay::ground_map(r, k, which.min(overlay::KINDS.len() - 1))?;
    let mut cells = vec![f32::NAN; r.n];
    let (mut sum, mut count) = (vec![0.0f32; r.header.towns.len()], vec![0u32; r.header.towns.len()]);
    for c in (0..r.n).filter(|&c| overlay::land(r, c)) {
        cells[c] = g.cells[c];
        if let Some(t) = overlay::market(r, k, c) {
            sum[t] += g.cells[c];
            count[t] += 1;
        }
    }
    Some((cells, sum.iter().zip(&count).map(|(s, &n)| if n > 0 { s / n as f32 } else { f32::NAN }).collect()))
}

/// Traffic: what passed through each square, half the weight over its eight ways (its own four
/// links and its neighbours' four that end on it), so that the region's sum counts each way once.
/// A town reads its own square's.
fn year_traffic(r: &Replay, k: usize, _: usize) -> Option<(Vec<f32>, Vec<f32>)> {
    let t = &r.traffic;
    if !t.kept() || k >= r.filled.min(r.ny) {
        return None;
    }
    let mut cells: Vec<f32> = (0..r.n).map(|c| if overlay::land(r, c) { 0.0 } else { f32::NAN }).collect();
    for c in 0..r.n {
        for s in 0..4 {
            let w = t.weight(r.n, k, c, s);
            if w <= 0.0 {
                continue;
            }
            let (dx, dy) = isostate_core::traffic::SLOTS[s];
            let (x, y) = ((c % r.w) as isize + dx, (c / r.w) as isize + dy);
            let ends = [Some(c), (x >= 0 && y >= 0 && (x as usize) < r.w && (y as usize) < r.h).then(|| y as usize * r.w + x as usize)];
            for e in ends.into_iter().flatten() {
                // (a way along the shore or a sea lane counts at a sea square's end too)
                cells[e] = cells[e].max(0.0) + 0.5 * w;
            }
        }
    }
    Some((cells, vec![f32::NAN; r.header.towns.len()]))
}

/// What passed through square `c` in year `k`: half the weight over its eight ways, as
/// `year_traffic` counts it, read from those ways alone. (A town's line read through the whole
/// year's ways took 37 ms on planet 7 in 1830, more than two frames.)
fn through(r: &Replay, k: usize, c: usize) -> Option<f32> {
    let t = &r.traffic;
    if !t.kept() || k >= r.filled.min(r.ny) || c >= r.n {
        return None;
    }
    let mut sum = 0.0f32;
    for s in 0..4 {
        // its own link this way, and the neighbour's that ends on it
        sum += t.weight(r.n, k, c, s);
        let (dx, dy) = isostate_core::traffic::SLOTS[s];
        let (x, y) = ((c % r.w) as isize - dx, (c / r.w) as isize - dy);
        if x >= 0 && y >= 0 && (x as usize) < r.w && (y as usize) < r.h {
            sum += t.weight(r.n, k, y as usize * r.w + x as usize, s);
        }
    }
    (overlay::land(r, c) || sum > 0.0).then_some(0.5 * sum)
}

/// A place's figure in year `k` from a year read whole: a town's own, or its square's; a square's
/// own, or its market town's; an area's from its squares, the sum or the mean of those with a
/// figure, or where none has one from the towns standing in it, the sum or their mean weighted
/// by their people.
fn from_year(r: &Replay, k: usize, total: bool, year: &(Vec<f32>, Vec<f32>), place: &Place) -> Option<f32> {
    let (cells, towns) = year;
    let ok = |v: Option<&f32>| v.copied().filter(|v| v.is_finite());
    let over = |inside: &dyn Fn(usize) -> bool| -> Option<f32> {
        let (mut sum, mut n) = (0.0f64, 0usize);
        for c in (0..r.n).filter(|&c| inside(c)) {
            if let Some(v) = ok(cells.get(c)) {
                (sum, n) = (sum + v as f64, n + 1);
            }
        }
        if n > 0 {
            return Some(if total { sum } else { sum / n as f64 } as f32);
        }
        let (mut sum, mut weight, mut any) = (0.0f64, 0.0f64, false);
        for t in (0..r.n_towns.min(r.header.towns.len())).filter(|&t| standing(r, k, t) && inside(r.header.towns[t].node)) {
            let Some(v) = ok(towns.get(t)) else { continue };
            let w = if total { 1.0 } else { r.town_pop.get(k * r.n_towns + t).copied().unwrap_or(0.0).max(0.0) as f64 };
            (sum, weight, any) = (sum + v as f64 * w, weight + w, true);
        }
        match (any, total) {
            (false, _) => None,
            (true, true) => Some(sum as f32),
            (true, false) => (weight > 0.0).then(|| (sum / weight) as f32),
        }
    };
    match place {
        Place::Town(t) => ok(towns.get(*t)).or_else(|| ok(cells.get(r.header.towns.get(*t)?.node))),
        Place::Square(c) => ok(cells.get(*c)).or_else(|| ok(towns.get(overlay::market(r, k, *c)?))),
        Place::Area(a) => over(&|c| a.holds(c)),
        Place::Region => over(&|_| true),
    }
}

/// How an area's figure is made of what lies in it, for the strip's tooltip.
pub fn how(m: M) -> &'static str {
    if let Some(rd) = reading(m) {
        return match (rd.total, m) {
            (true, M::AREAS) => "An area's figure is the sum of its towns'.",
            (true, _) => "An area's figure is the sum of its squares'.",
            (false, _) => "An area's figure is its squares' mean, each a square of ground.",
        };
    }
    match (m.row().total, m.row().town.is_some()) {
        (true, true) => "An area's figure is the sum of its towns'.",
        (true, false) => "An area's figure is the sum of its squares'.",
        (false, true) => "An area's figure is its towns' mean, weighted by their people.",
        (false, false) => "An area's figure is its squares' mean, each a square of ground.",
    }
}

/// A measure's figure over what lies in `inside` in year `k`: the sum for a total, and for a
/// rate the mean, of the towns standing there weighted by their people where the measure is a
/// town's, or else of its land squares. None where nothing there has a figure.
pub fn area_value(r: &Replay, k: usize, m: M, which: usize, inside: &dyn Fn(usize) -> bool) -> Option<f32> {
    let row = m.row();
    let (mut sum, mut weight, mut any) = (0.0f64, 0.0f64, false);
    if let Some(town) = row.town {
        for t in (0..r.n_towns.min(r.header.towns.len())).filter(|&t| standing(r, k, t) && inside(r.header.towns[t].node)) {
            let Some(v) = town(r, k, which, t).filter(|v| v.is_finite()) else { continue };
            let w = if row.total { 1.0 } else { r.town_pop.get(k * r.n_towns + t).copied().unwrap_or(0.0).max(0.0) as f64 };
            (sum, weight, any) = (sum + v as f64 * w, weight + w, true);
        }
    } else if let Some(at) = row.at {
        for c in (0..r.n).filter(|&c| overlay::land(r, c) && inside(c)) {
            let Some(v) = at(r, k, which, c).filter(|v| v.is_finite()) else { continue };
            (sum, weight, any) = (sum + v as f64, weight + 1.0, true);
        }
    }
    if !any {
        return None;
    }
    if row.total {
        Some(sum as f32)
    } else {
        (weight > 0.0).then(|| (sum / weight) as f32)
    }
}

/// A place's figures, one a year for the first `years`.
pub fn series(r: &Replay, m: M, which: usize, place: &Place, years: usize) -> Vec<f32> {
    if let Some(rd) = reading(m) {
        // a town or a square read from its own square alone, where that is cheaper
        let own = match (rd.square, place) {
            (Some(f), Place::Square(c)) => Some((f, *c)),
            (Some(f), Place::Town(t)) => r.header.towns.get(*t).map(|tw| (f, tw.node)),
            _ => None,
        };
        if let Some((f, c)) = own {
            return (0..years.min(r.ny)).map(|k| f(r, k, c).unwrap_or(f32::NAN)).collect();
        }
        return (0..years.min(r.ny)).map(|k| (rd.year)(r, k, which).and_then(|y| from_year(r, k, rd.total, &y, place)).unwrap_or(f32::NAN)).collect();
    }
    let v = |k: usize| -> Option<f32> {
        match place {
            Place::Town(t) => town_value(r, k, m, which, *t),
            Place::Square(c) => square_value(r, k, m, which, *c),
            Place::Area(a) => area_value(r, k, m, which, &|c| a.holds(c)),
            Place::Region => area_value(r, k, m, which, &|_| true),
        }
    };
    (0..years.min(r.ny)).map(|k| v(k).unwrap_or(f32::NAN)).collect()
}

/// What the strip draws: its places, each with its colour, width and strength, the region first.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub place: Place,
    pub col: [u8; 3],
    pub width: f32,
    pub alpha: f32,
    /// its number on the map, for a pin
    pub pin: Option<usize>,
}

/// The pins' inks: blue, green, plum and rust, apart from the held line's ink and the hover's.
pub const PIN_INKS: [[u8; 3]; PINS] = [[46, 96, 150], [58, 128, 82], [132, 70, 128], [176, 92, 46]];
const HELD_INK: [u8; 3] = [51, 43, 36];
const HOVER_INK: [u8; 3] = [196, 132, 52];
const REGION_INK: [u8; 3] = [120, 107, 92];
/// The year a change is counted since, the diverging inks' red, and the span's band.
const SINCE_INK: Color = Color::srgb(0.52, 0.22, 0.17);
const SPAN_INK: Color = Color::srgba(0.45, 0.55, 0.62, 0.22);

/// The lines of the strip: the region faintly, the pins, the held place and the place rested on.
pub fn lines(g: &Graph, held: Option<Place>) -> Vec<Line> {
    let mut out = vec![Line { place: Place::Region, col: REGION_INK, width: 2.2, alpha: 0.4, pin: None }];
    for (i, p) in g.pins.iter().enumerate().take(PINS) {
        out.push(Line { place: p.clone(), col: PIN_INKS[i], width: 1.6, alpha: 1.0, pin: Some(i + 1) });
    }
    let held = g.area.clone().map(Place::Area).or(held);
    if let Some(h) = held.filter(|h| !g.pins.contains(h)) {
        out.push(Line { place: h, col: HELD_INK, width: 1.8, alpha: 1.0, pin: None });
    }
    if let Some(h) = g.hover.clone().filter(|h| !out.iter().any(|l| &l.place == h)) {
        out.push(Line { place: h, col: HOVER_INK, width: 1.8, alpha: 1.0, pin: None });
    }
    out
}

/// What the region's line was read for: the measure, its good, the years and the run.
type RegionKey = (M, usize, usize, usize);

/// The graph's places: pins, a drawn area, and what the pointer rests on.
#[derive(Resource, Default)]
pub struct Graph {
    pub pins: Vec<Place>,
    pub area: Option<Area>,
    /// the place rested on, shown once the pointer has stayed `REST`
    pub hover: Option<Place>,
    /// the place under the pointer, and since when
    resting: Option<(Place, f32)>,
    /// an area being drawn: where the drag began, on the map
    dragging: Option<(f32, f32)>,
    /// the region's line, and what it was read for
    region: Option<(RegionKey, Vec<f32>)>,
    /// the region's line being read off the main thread: a read of every square in every year
    /// takes a frame's time and more
    region_task: Option<(RegionKey, bevy::tasks::Task<Vec<f32>>)>,
    /// raised whenever the strip is painted, for a script's `print`
    pub painted: u64,
    /// the lines last painted
    pub drawn: Vec<Line>,
    /// how long the last painting took, in ms, and the longest, for a script's `print`
    pub paint_ms: (f32, f32),
}

impl Graph {
    /// The trail's place pinned, unless it is already, or four are.
    pub fn pin(&mut self, p: Place) {
        if self.pins.len() < PINS && !self.pins.contains(&p) && p != Place::Region {
            self.pins.push(p);
        }
    }
}

#[derive(Component)]
struct Strip;
#[derive(Component)]
struct StripPlot;
#[derive(Component)]
struct StripYear;
/// The year a change is counted since, a line on the strip.
#[derive(Component)]
struct StripSince;
/// The span chosen, a band on the strip.
#[derive(Component)]
struct StripSpan;
/// Play or stop the span.
#[derive(Component, Clone, Copy)]
pub struct PlayButton;
/// A speed for the span, in years a second.
#[derive(Component, Clone, Copy)]
pub struct SpeedChip(pub u8);
/// The span let go.
#[derive(Component, Clone, Copy)]
pub struct ClearSpan;
#[derive(Component)]
struct StripHead;
#[derive(Component)]
struct StripHi;
#[derive(Component)]
struct StripLo;
/// The tag at the pointer.
#[derive(Component)]
struct PointerTag;
/// Pin the trail's place.
#[derive(Component, Clone, Copy)]
pub struct PinButton;
/// A pin taken away, by its place in the list.
#[derive(Component, Clone, Copy)]
pub struct Unpin(pub usize);
/// The drawn area cleared.
#[derive(Component, Clone, Copy)]
pub struct ClearArea;
/// A pin's numbered mark on the map.
#[derive(Component)]
struct PinMark;
/// The drawn area's outline on the map.
#[derive(Resource)]
struct AreaMesh(Handle<Mesh>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Graph>()
        .init_resource::<Play>()
        .add_systems(Startup, setup)
        .add_systems(Update, (span_input, play).chain().before(crate::overlay::paint))
        .add_systems(Update, (rest, area_input, buttons, paint, place_strip, tag, pin_marks, area_outline).chain().after(crate::overlay::paint));
}

fn setup(mut commands: Commands, font: Res<UiFont>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let f = font.0.clone();
    commands
        .spawn((
            crate::showcase::NotInShowcase,
            Node { position_type: PositionType::Absolute, flex_direction: FlexDirection::Column, display: Display::None, border_radius: BorderRadius::all(Val::Px(12.0)), overflow: Overflow::clip(), ..default() },
            BackgroundColor(crate::ui::PAPER),
            GlobalZIndex(9),
            Interaction::default(),
            FocusPolicy::Block,
            crate::ui::UiBlock,
            RelativeCursorPosition::default(),
            Strip,
        ))
        .with_children(|s| {
            // what the lines are, a row of small words and chips
            s.spawn((Node { height: Val::Px(HEAD_H), align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::horizontal(Val::Px(12.0)), overflow: Overflow::clip_x(), ..default() }, StripHead));
            s.spawn(Node { height: Val::Px(PLOT_H), ..default() }).with_children(|row| {
                // the scale's ends, at the left of the plot
                row.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, padding: UiRect::new(Val::Px(12.0), Val::Px(4.0), Val::Px(2.0), Val::Px(4.0)), ..default() })
                    .with_children(|c| {
                        c.spawn((text(&f, "", 11.0, MUTED), TextLayout::default().with_no_wrap(), StripHi));
                        c.spawn((text(&f, "", 11.0, MUTED), TextLayout::default().with_no_wrap(), StripLo));
                    });
                row.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(0.0), height: Val::Px(PLOT_H), ..default() }, ImageNode::default(), Interaction::default(), RelativeCursorPosition::default(), StripPlot)).with_children(|p| {
                    // the span chosen, under the lines' marks; the year counted since; the year on screen
                    p.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(0.0), bottom: Val::Px(0.0), display: Display::None, ..default() }, BackgroundColor(SPAN_INK), StripSpan));
                    p.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(2.0), display: Display::None, ..default() }, BackgroundColor(SINCE_INK), StripSince));
                    p.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(1.5), ..default() }, BackgroundColor(INK.with_alpha(0.55)), StripYear));
                });
            });
        });
    commands.spawn((
        crate::showcase::NotInShowcase,
        Node { position_type: PositionType::Absolute, padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(8.0)), display: Display::None, ..default() },
        BackgroundColor(INK.with_alpha(0.88)),
        GlobalZIndex(30),
        PointerTag,
    ))
    .with_children(|t| {
        t.spawn((text(&f, "", 13.0, Color::WHITE), TextLayout::default().with_no_wrap()));
    });
    let mesh = meshes.add(crate::placeholder_mesh());
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Blend, ..default() });
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat), bevy::light::NotShadowCaster));
    commands.insert_resource(AreaMesh(mesh));
}

/// A drag along the strip chooses a span of years; a press with no drag puts the clock on the
/// year pressed. Play plays the span and stops it, a speed chip sets its pace, and the cross
/// lets it go.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn span_input(
    mut p: ResMut<Play>,
    mut tl: ResMut<Timeline>,
    data: Res<Data>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    plot: Query<(&Interaction, &RelativeCursorPosition), With<StripPlot>>,
    plays: Query<&Interaction, (Changed<Interaction>, With<PlayButton>)>,
    speeds: Query<(&Interaction, &SpeedChip), Changed<Interaction>>,
    clears: Query<&Interaction, (Changed<Interaction>, With<ClearSpan>)>,
) {
    let now = time.elapsed_secs();
    let latest = data.latest();
    let year = |x: f32| crate::ui::timeline_year(x, last(&data)).min(latest);
    for (i, rel) in &plot {
        let Some(n) = rel.normalized else { continue };
        if *i == Interaction::Pressed && mouse.just_pressed(MouseButton::Left) {
            p.dragging = Some(year(n.x));
        }
        let Some(from) = p.dragging else { continue };
        let to = year(n.x);
        if mouse.pressed(MouseButton::Left) {
            if to != from {
                p.stop();
                p.span = Some((from.min(to), from.max(to)));
            }
        } else {
            p.dragging = None;
            if to == from {
                // a press with no drag: the clock to that year, as on the timeline
                p.stop();
                tl.playing = false;
                tl.t = from as f32;
            }
        }
    }
    if plays.iter().any(|i| *i == Interaction::Pressed) {
        if p.playing() {
            p.stop();
        } else {
            p.start(now);
        }
    }
    for (i, c) in &speeds {
        if *i == Interaction::Pressed {
            let held = p.year_at(now);
            p.speed = PLAY_SPEEDS[c.0 as usize % PLAY_SPEEDS.len()];
            // a span playing goes on from the year it shows, at the new pace
            if let Some(k) = held {
                p.rate = Some(p.speed);
                p.began = (now, k);
            }
        }
    }
    if clears.iter().any(|i| *i == Interaction::Pressed) {
        p.stop();
        p.span = None;
    }
}

/// A span playing puts the clock on its years in turn, round and round, with the base as paper
/// (`MapOverlay::paper`); the clock started, or the view put away, stops it.
fn play(mut p: ResMut<Play>, mut tl: ResMut<Timeline>, mut ov: ResMut<MapOverlay>, time: Res<Time>, data: Res<Data>) {
    if p.playing() && (!ov.on() || tl.playing) {
        p.stop();
    }
    let paper = p.playing();
    if ov.paper != paper {
        ov.paper = paper;
    }
    let Some(k) = p.year_at(time.elapsed_secs()) else { return };
    let k = k.min(data.latest()) as f32;
    if tl.t != k {
        tl.t = k;
        p.shown += 1;
    }
}

/// The place under the pointer, drawn once it has rested there a quarter of a second.
fn rest(mut g: ResMut<Graph>, hovered: Res<crate::cursor::Hovered>, ov: Res<MapOverlay>, time: Res<Time>) {
    let now = time.elapsed_secs();
    let under = hovered.0.filter(|_| ov.on()).and_then(Place::of_pick);
    match (&g.resting, &under) {
        (Some((p, _)), Some(u)) if p == u => {}
        _ => {
            g.resting = under.clone().map(|u| (u, now));
            if g.hover.is_some() && under.is_none() {
                g.hover = None;
            }
        }
    }
    let due = g.resting.as_ref().filter(|(_, since)| now - since >= REST).map(|r| r.0.clone());
    if due.is_some() && g.hover != due {
        g.hover = due;
    }
}

/// Shift and a drag on the map draws an area, which is the place until it is cleared.
#[allow(clippy::too_many_arguments)]
fn area_input(
    mut g: ResMut<Graph>,
    ov: Res<MapOverlay>,
    data: Res<Data>,
    ui: Res<crate::ui::UiState>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCam>>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let at = || {
        let (cam, cam_t) = cams.single().ok()?;
        let c = windows.single().ok()?.cursor_position()?;
        let ray = cam.viewport_to_world(cam_t, c).ok()?;
        crate::ground_hit(&data.g, ray).map(|p| (p.x, p.z))
    };
    if buttons.just_pressed(MouseButton::Left) && shift && ov.on() && !ui.hover {
        g.dragging = at();
    }
    let Some(from) = g.dragging else { return };
    if let Some(to) = at() {
        let area = Area::of(&data.r, from, to);
        if g.area.as_ref() != Some(&area) {
            g.area = Some(area);
        }
    }
    if !buttons.pressed(MouseButton::Left) {
        g.dragging = None;
        // a press with no drag draws nothing
        if g.area.as_ref().is_some_and(|a| a.cells.is_empty()) {
            g.area = None;
        }
    }
}

/// Whether Shift and a press on the map is drawing an area, so that the camera leaves it alone.
pub fn drawing(world_keys: &ButtonInput<KeyCode>, ov: &MapOverlay) -> bool {
    ov.on() && world_keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}

fn buttons(
    mut g: ResMut<Graph>,
    picked: Res<Picked>,
    pins: Query<&Interaction, (Changed<Interaction>, With<PinButton>)>,
    unpins: Query<(&Interaction, &Unpin), Changed<Interaction>>,
    clears: Query<&Interaction, (Changed<Interaction>, With<ClearArea>)>,
) {
    if pins.iter().any(|i| *i == Interaction::Pressed) {
        if let Some(p) = held(&g, &picked) {
            g.pin(p);
        }
    }
    for (i, u) in &unpins {
        if *i == Interaction::Pressed && u.0 < g.pins.len() {
            g.pins.remove(u.0);
        }
    }
    if clears.iter().any(|i| *i == Interaction::Pressed) {
        g.area = None;
    }
}

/// The trail's place: a drawn area while there is one, or else the town or square clicked.
pub fn held(g: &Graph, picked: &Picked) -> Option<Place> {
    g.area.clone().map(Place::Area).or_else(|| picked.what.and_then(Place::of_pick))
}

/// The last year the timeline spans, counted from the first (ui.rs `timeline_last`).
fn last(data: &Data) -> usize {
    crate::ui::timeline_last(data)
}

/// The strip painted again when one of its lines, its measure or its years change.
#[allow(clippy::too_many_arguments)]
fn paint(
    mut commands: Commands,
    mut g: ResMut<Graph>,
    ov: Res<MapOverlay>,
    data: Res<Data>,
    picked: Res<Picked>,
    font: Res<UiFont>,
    mut images: ResMut<Assets<Image>>,
    layout: Res<crate::layout::Layout>,
    mut strip: Query<&mut Node, With<Strip>>,
    mut plot: Query<&mut ImageNode, With<StripPlot>>,
    head: Query<(Entity, Option<&Children>), With<StripHead>>,
    mut ends: (Query<&mut Text, (With<StripHi>, Without<StripLo>)>, Query<&mut Text, (With<StripLo>, Without<StripHi>)>),
    mut drawn: Local<Option<(Vec<Line>, Option<M>, usize, usize, usize, f32, bool, (Option<(usize, usize)>, bool, u32))>>,
    mut height: ResMut<crate::layout::StripHeight>,
    play: Res<Play>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let Ok(mut node) = strip.single_mut() else { return };
    let r = &data.r;
    let m = ov.stack.main().filter(|_| ov.on());
    let show = m.is_some();
    crate::ui::put(&mut node, |n| &mut n.display, if show { Display::Flex } else { Display::None });
    // the panels and the map stop above the strip while it stands
    let h = if show { STRIP_H } else { 0.0 };
    if height.0 != h {
        height.0 = h;
    }
    let Some(m) = m else {
        *drawn = None;
        return;
    };
    let which = ov.which(m);
    let years = data.latest() + 1;
    let last = last(&data);
    let width = layout.rects.timeline.w;
    let want = lines(&g, held(&g, &picked));
    // the region's line, read off the main thread, and drawn when it comes
    let rk: RegionKey = (m, which, years, std::sync::Arc::as_ptr(&data.r) as usize);
    if g.region.as_ref().is_none_or(|(k, _)| *k != rk) && follows(m) {
        if let Some((k, task)) = g.region_task.as_mut() {
            if *k != rk {
                g.region_task = None;
            } else if let Some(v) = bevy::tasks::futures::check_ready(task) {
                g.region = Some((rk, v));
                g.region_task = None;
            }
        }
        if g.region.as_ref().is_none_or(|(k, _)| *k != rk) && g.region_task.is_none() {
            let r = data.r.clone();
            let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { series(&r, m, which, &Place::Region, years) });
            g.region_task = Some((rk, task));
        }
    }
    let region = g.region.as_ref().filter(|(k, _)| *k == rk).map(|(_, v)| v.clone());
    let key = (want.clone(), Some(m), which, years, last, width, region.is_some(), (play.span, play.playing(), play.speed as u32));
    if drawn.as_ref() == Some(&key) {
        return;
    }
    *drawn = Some(key);
    let t0 = std::time::Instant::now();
    g.painted += 1;
    g.drawn = want.clone();
    // the head: the measure, how an area counts, and a chip for each line
    let f = font.0.clone();
    let follows = follows(m);
    if let Ok((e, children)) = head.single() {
        if let Some(ch) = children {
            for c in ch.iter() {
                commands.entity(c).despawn();
            }
        }
        let good = match m.row().takes {
            Takes::Good => r.header.goods.get(which).map(|g| format!(" \u{00b7} {}", g.label.to_lowercase())).unwrap_or_default(),
            Takes::Ground => overlay::KINDS.get(which).map(|k| format!(" \u{00b7} {}", k.label.to_lowercase())).unwrap_or_default(),
            Takes::Nothing => String::new(),
        };
        let unit = unit(m);
        commands.entity(e).with_children(|h| {
            // (a line that counts less than the measure's name would say is named for what it counts)
            let title = format!("{}{good}", line_term(m));
            let says = if follows {
                match reading(m) {
                    Some(rd) => format!("{} {}", rd.says, how(m)),
                    None => format!("The figure at each place over the years played. {}", how(m)),
                }
            } else {
                why_none(m).to_string()
            };
            h.spawn((text(&f, &title, 13.0, INK), TextLayout::default().with_no_wrap(), Interaction::default(), crate::tips::Tip::new(&title, crate::tips::TipBody { term: title.clone(), value: (!unit.is_empty()).then(|| unit.to_string()), says: crate::words::glossary().pieces(&says, None), ..default() })));
            if !follows {
                let none = "No line for this measure";
                h.spawn((text(&f, none, 12.0, MUTED), TextLayout::default().with_no_wrap(), Interaction::default(), crate::tips::Tip::new(none, crate::tips::TipBody { term: none.into(), says: crate::words::glossary().pieces(why_none(m), None), ..default() })));
                return;
            }
            for l in &want {
                let ink = Color::srgb_u8(l.col[0], l.col[1], l.col[2]).with_alpha(l.alpha.max(0.5));
                h.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }).with_children(|c| {
                    c.spawn((Node { width: Val::Px(12.0), height: Val::Px(3.0), border_radius: BorderRadius::all(Val::Px(1.5)), ..default() }, BackgroundColor(ink)));
                    let name = match l.pin {
                        Some(n) => format!("{n} {}", l.place.name(r)),
                        None => l.place.name(r),
                    };
                    c.spawn((text(&f, &name, 12.0, INK), TextLayout::default().with_no_wrap()));
                    if let Some(n) = l.pin {
                        crate::ui::small_button(c, &f, "\u{00d7}", Unpin(n - 1));
                    } else if matches!(l.place, Place::Area(_)) {
                        crate::ui::small_button(c, &f, "\u{00d7}", ClearArea);
                    }
                });
            }
            if g.pins.len() < PINS && held(&g, &picked).is_some_and(|p| !g.pins.contains(&p)) {
                crate::ui::small_button(h, &f, "Pin", PinButton);
            }
            // the span dragged along the strip: its years, Play or Stop, its pace and a cross
            if let Some((a, b)) = play.span {
                h.spawn(Node { flex_grow: 1.0, ..default() });
                let words = format!("{} to {}", r.y0 + a as i32, r.y0 + b as i32);
                let says = "The years dragged along the strip. Play shows them in turn, round and round, on paper with no houses; Stop brings back the year's scenery.";
                h.spawn((text(&f, &words, 12.0, INK), TextLayout::default().with_no_wrap(), Interaction::default(), crate::tips::Tip::new("Span", crate::tips::TipBody { term: "Span".into(), value: Some(words.clone()), says: crate::words::glossary().pieces(says, None), ..default() })));
                crate::ui::small_button(h, &f, if play.playing() { "Stop" } else { "Play" }, PlayButton);
                let accent = Color::srgb(0.55, 0.42, 0.30);
                for (i, v) in PLAY_SPEEDS.iter().enumerate() {
                    crate::ui::chip_button(h, &f, &format!("{v:.0}/s"), (play.speed - v).abs() < 0.01, accent, SpeedChip(i as u8));
                }
                crate::ui::small_button(h, &f, "\u{00d7}", ClearSpan);
            }
        });
    }
    // the lines
    let Ok(mut img) = plot.single_mut() else { return };
    let plot_w = (width - strip_gutter()).max(40.0);
    let mut drawn_lines = Vec::new();
    let mut all = Vec::new();
    // by ratio where the map's colours are, so a square's rent reads against the region's mean
    // and not as a line along the foot; nought and less are left out on that scale
    let log = m.scaled() && ov.log(m);
    let lay = |v: f32| if !log { v } else if v > 0.0 { v.ln() } else { f32::NAN };
    for l in want.iter().filter(|_| follows) {
        let vals = if l.place == Place::Region {
            match &region {
                Some(v) => v.clone(),
                None => continue,
            }
        } else {
            series(r, m, which, &l.place, years)
        };
        let vals: Vec<f32> = vals.into_iter().map(lay).collect();
        all.extend(vals.iter().copied().filter(|v| v.is_finite()));
        drawn_lines.push((vals, l.col, l.width, l.alpha));
    }
    // the scale: from nought for a total, so an area and the region read against nothing
    let rg = chart::range(&all).map(|(lo, hi)| if total(m) && !log { (lo.min(0.0), hi) } else { (lo, hi) }).unwrap_or((0.0, 1.0));
    let strips: Vec<chart::StripLine> = drawn_lines.iter().map(|(v, c, w, a)| chart::StripLine { vals: v, col: *c, width: *w, alpha: *a }).collect();
    let p = chart::plot_strip(plot_w, PLOT_H, &strips, last, r.y0, rg);
    img.image = images.add(chart::image(&p));
    let words = |v: f32| written(m, v);
    let back = |v: f32| if log { v.exp() } else { v };
    // (two ends that the figure's words give alike are written with the places that tell them apart)
    let (hi, lo) = if all.is_empty() {
        (String::new(), String::new())
    } else {
        let (lo, hi) = chart::ends_apart(back(rg.0), back(rg.1), &words);
        (hi, lo)
    };
    for mut t in &mut ends.0 {
        t.0 = hi.clone();
    }
    for mut t in &mut ends.1 {
        t.0 = lo.clone();
    }
    let ms = t0.elapsed().as_secs_f32() * 1e3;
    g.paint_ms = (ms, g.paint_ms.1.max(ms));
}

/// The room at the strip's left for the scale's ends, which is the timeline's before its track.
fn strip_gutter() -> f32 {
    crate::ui::TIMELINE_TRACK_LEFT
}

/// The strip stands on the timeline, its plot over the timeline's track, and the line of the
/// year on screen through it where the knob stands.
#[allow(clippy::type_complexity)]
fn place_strip(
    layout: Res<crate::layout::Layout>,
    tl: Res<Timeline>,
    data: Res<Data>,
    track: Query<(&ComputedNode, &UiGlobalTransform), With<crate::ui::TimelineTrack>>,
    mut strip: Query<&mut Node, (With<Strip>, Without<StripPlot>, Without<StripYear>)>,
    mut plot: Query<&mut Node, (With<StripPlot>, Without<Strip>, Without<StripYear>)>,
    mut year: Query<&mut Node, (With<StripYear>, Without<Strip>, Without<StripPlot>)>,
    mut marks: Query<(&mut Node, Has<StripSince>), (Or<(With<StripSince>, With<StripSpan>)>, Without<Strip>, Without<StripPlot>, Without<StripYear>)>,
    ov: Res<MapOverlay>,
    play: Res<Play>,
) {
    let t = layout.rects.timeline;
    let Ok(mut s) = strip.single_mut() else { return };
    crate::ui::put(&mut s, |n| &mut n.left, Val::Px(t.x));
    crate::ui::put(&mut s, |n| &mut n.width, Val::Px(t.w));
    crate::ui::put(&mut s, |n| &mut n.top, Val::Px(t.y - HEAD_H - PLOT_H - 6.0));
    // the plot over the track, as the interface lays it out
    let (left, w) = match track.single() {
        Ok((cn, gt)) if cn.size.x > 0.0 => {
            let inv = cn.inverse_scale_factor;
            ((gt.translation.x - 0.5 * cn.size.x) * inv - t.x, cn.size.x * inv)
        }
        _ => (strip_gutter(), (t.w - strip_gutter() - 60.0).max(40.0)),
    };
    for mut p in &mut plot {
        crate::ui::put(&mut p, |n| &mut n.left, Val::Px(left));
        crate::ui::put(&mut p, |n| &mut n.width, Val::Px(w));
    }
    let last = last(&data).max(1) as f32;
    for mut y in &mut year {
        crate::ui::put(&mut y, |n| &mut n.left, Val::Percent((tl.t / last * 100.0).clamp(0.0, 100.0)));
    }
    let at = |k: usize| Val::Percent((k as f32 / last * 100.0).clamp(0.0, 100.0));
    // the year a change is counted since, while the Colour row shows one since a year held
    let since = ov.trend_shown().and_then(|s| match s.when {
        crate::overlay::trend::When::Year(y) => Some(y),
        crate::overlay::trend::When::Back(_) => None,
    });
    for (mut n, is_since) in &mut marks {
        if is_since {
            crate::ui::put(&mut n, |n| &mut n.display, if since.is_some() { Display::Flex } else { Display::None });
            if let Some(y) = since {
                crate::ui::put(&mut n, |n| &mut n.left, at(y));
            }
        } else {
            crate::ui::put(&mut n, |n| &mut n.display, if play.span.is_some() { Display::Flex } else { Display::None });
            if let Some((a, b)) = play.span {
                crate::ui::put(&mut n, |n| &mut n.left, at(a));
                crate::ui::put(&mut n, |n| &mut n.width, Val::Percent(((b - a) as f32 / last * 100.0).clamp(0.0, 100.0)));
            }
        }
    }
}

/// The tag at the pointer: the Colour and Contours rows' figures at the square rested on.
#[allow(clippy::too_many_arguments)]
fn tag(
    g: Res<Graph>,
    ov: Res<MapOverlay>,
    data: Res<Data>,
    tl: Res<Timeline>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut q: Query<(&mut Node, &Children), With<PointerTag>>,
    mut texts: Query<&mut Text>,
) {
    let Ok((mut node, ch)) = q.single_mut() else { return };
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let words = g.hover.as_ref().filter(|_| ov.on()).and_then(|p| tag_words(r, &ov, k, p));
    let at = windows.single().ok().and_then(|w| w.cursor_position());
    match (words, at) {
        (Some(w), Some(at)) => {
            crate::ui::put(&mut node, |n| &mut n.display, Display::Flex);
            crate::ui::put(&mut node, |n| &mut n.left, Val::Px(at.x + 16.0));
            crate::ui::put(&mut node, |n| &mut n.top, Val::Px(at.y + 14.0));
            for c in ch.iter() {
                if let Ok(mut t) = texts.get_mut(c) {
                    if t.0 != w {
                        t.0 = w.clone();
                    }
                }
            }
        }
        _ => crate::ui::put(&mut node, |n| &mut n.display, Display::None),
    }
}

/// The tag's words at a place: "Coal £0.41 · Reach 12 km".
pub fn tag_words(r: &Replay, ov: &MapOverlay, k: usize, p: &Place) -> Option<String> {
    let mut parts = Vec::new();
    for row in [overlay::Row::Colour, overlay::Row::Contours] {
        let Some(m) = ov.stack.get(row) else { continue };
        let which = ov.which(m);
        let v = match p {
            Place::Town(t) => town_value(r, k, m, which, *t),
            Place::Square(c) => square_value(r, k, m, which, *c),
            _ => None,
        };
        let Some(v) = v.filter(|v| v.is_finite()) else { continue };
        let name = match m.row().takes {
            Takes::Good => r.header.goods.get(which).map_or(m.row().term.to_string(), |g| g.label.clone()),
            _ => m.row().term.to_string(),
        };
        let figure = if m.row().money { overlay::coin(v) } else { (m.row().tick)(v) };
        let unit = if m.row().money || figure.ends_with(m.row().unit) { String::new() } else { format!(" {}", m.row().unit) };
        parts.push(format!("{name} {figure}{unit}").trim_end().to_string());
    }
    (!parts.is_empty()).then(|| parts.join(" \u{00b7} "))
}

/// A numbered mark on the map at each pin, in its line's ink.
fn pin_marks(mut commands: Commands, g: Res<Graph>, ov: Res<MapOverlay>, data: Res<Data>, font: Res<UiFont>, old: Query<Entity, With<PinMark>>, mut drawn: Local<Option<(Vec<Place>, bool)>>) {
    let want = (g.pins.clone(), ov.on());
    if drawn.as_ref() == Some(&want) {
        return;
    }
    *drawn = Some(want);
    for e in &old {
        commands.entity(e).despawn();
    }
    if !ov.on() {
        return;
    }
    for (i, p) in g.pins.iter().enumerate() {
        let Some((x, z)) = p.spot(&data) else { continue };
        let ink = PIN_INKS[i % PINS];
        let at = Vec3::new(x, crate::world::height_at(&data.g, x, z).max(0.0), z);
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, width: Val::Px(20.0), height: Val::Px(20.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
                BackgroundColor(Color::srgb_u8(ink[0], ink[1], ink[2])),
                BorderColor::all(Color::WHITE),
                Visibility::Hidden,
                GlobalZIndex(-1),
                // (below and right of the spot, clear of a town's name over it)
                crate::marks::At { p: at, half: Vec2::new(-6.0, -6.0) },
                PinMark,
            ))
            .with_children(|b| {
                b.spawn(text(&font.0, &format!("{}", i + 1), 12.0, Color::WHITE));
            });
    }
}

/// The drawn area's outline on the ground: a cream line on a dark casing, about two pixels wide
/// however far the camera stands.
#[allow(clippy::too_many_arguments)]
fn area_outline(g: Res<Graph>, ov: Res<MapOverlay>, data: Res<Data>, o: Res<crate::Orbit>, mesh: Res<AreaMesh>, mut meshes: ResMut<Assets<Mesh>>, mut drawn: Local<Option<(Option<Area>, u32)>>) {
    let want = g.area.clone().filter(|_| ov.on());
    // (the width in steps of a fifth, so a zoom draws it again only now and then)
    let step = (o.dist.max(1.0).ln() * 5.0).round() as u32;
    if drawn.as_ref() == Some(&(want.clone(), step)) {
        return;
    }
    *drawn = Some((want.clone(), step));
    let w = (0.0028 * (step as f32 / 5.0).exp()).max(0.03);
    let mut b = Builder::default();
    if let Some(a) = want {
        let (x0, x1) = (a.from.0.min(a.to.0), a.from.0.max(a.to.0));
        let (z0, z1) = (a.from.1.min(a.to.1), a.from.1.max(a.to.1));
        let pts = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)];
        crate::cursor::closed(&mut b, &data, &pts, 0.0, 2.0 * w, [0.05, 0.05, 0.05, 0.6]);
        crate::cursor::closed(&mut b, &data, &pts, 0.0, w, [1.0, 0.97, 0.9, 0.95]);
    }
    if let Some(mut m) = meshes.get_mut(&mesh.0) {
        *m = if b.is_empty() { crate::placeholder_mesh() } else { crate::meshkit::into_mesh(b) };
    }
}
