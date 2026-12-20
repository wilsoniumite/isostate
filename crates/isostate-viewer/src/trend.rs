//! Change on the map views: a view coloured by how its figure has changed
//! since a year, as a rate in per cent a year or in the measure's own unit,
//! and the towns that rose and fell fastest by it (docs/designs/map-views.md,
//! "Time"). The year counted since is set two ways: so many years back from
//! the clock (5, 10 or 30, the chips that were the Trend, which move with the
//! clock), or a year held, set with Shift and a click on the timeline.
//!
//! This file is the reckoning alone, kept apart from the painting: what each
//! square and each town held at the two ends (`figures`), the change between
//! them (`rate`, `trend_map`), where the scale's ends stand in a year
//! (`trend_ends`) and the movers (`movers`). `overlay::trend_wash` paints it,
//! one tint to a square.
//!
//! Where the years come from. A recorded run holds every year it played, and
//! a live game every year since 1750 in the same arrays (`live::apply_year`
//! writes each year as it closes; a game gone on with from a save plays its
//! years again), so the year counted since is held whenever the clock is past
//! it. A change is of whole years: the months a live game keeps of its prices
//! and wages (`live::Months`) are not used. Before the year counted since can
//! be had (1760 for ten years back) the view says so and paints nothing.

use super::*;

/// How many years a trend looks back over.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Span {
    Five,
    Ten,
    Thirty,
}

impl Span {
    pub const ALL: [Span; 3] = [Span::Five, Span::Ten, Span::Thirty];

    pub fn years(self) -> usize {
        match self {
            Span::Five => 5,
            Span::Ten => 10,
            Span::Thirty => 30,
        }
    }

    /// The word on its chip.
    pub fn chip(self) -> &'static str {
        match self {
            Span::Five => "5 years",
            Span::Ten => "10 years",
            Span::Thirty => "30 years",
        }
    }

    /// Its word on the command line and in scripts, after `trend` (`residents+trend10`, `trend:10`).
    pub fn word(self) -> &'static str {
        match self {
            Span::Five => "5",
            Span::Ten => "10",
            Span::Thirty => "30",
        }
    }

    pub fn parse(w: &str) -> Option<Span> {
        Span::ALL.into_iter().find(|s| s.word() == w.trim())
    }
}

/// The year a change is counted since: so many years back from the clock,
/// moving with it, or a year held (as an index from the run's first).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum When {
    Back(Span),
    Year(usize),
}

/// A change shown on the map: since when, and whether in per cent a year or in
/// the measure's own unit (`own`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Since {
    pub when: When,
    pub own: bool,
}

impl From<Span> for Since {
    fn from(s: Span) -> Since {
        Since { when: When::Back(s), own: false }
    }
}

impl Since {
    /// Since a year held, in per cent a year.
    pub fn year(k: usize) -> Since {
        Since { when: When::Year(k), own: false }
    }

    /// The year counted from, for the clock at year `k`: None where it is not
    /// before the clock's (too near the run's start, or a year held at or after
    /// the clock's).
    pub fn first(self, k: usize) -> Option<usize> {
        match self.when {
            When::Back(s) => k.checked_sub(s.years()),
            When::Year(y) => (y < k).then_some(y),
        }
    }

    /// The chip it is, if it is one of the three that move with the clock.
    pub fn span(self) -> Option<Span> {
        match self.when {
            When::Back(s) => Some(s),
            When::Year(_) => None,
        }
    }

    /// The same, in the other unit.
    pub fn in_own(self, own: bool) -> Since {
        Since { own, ..self }
    }
}

/// The change's setting as a word after a view (`+trend10`, `+trendoff`,
/// `+since1820` for a year held, of a run that begins in `y0`): Some(None)
/// for off, None if the word is not one.
pub fn parse_word(w: &str, y0: i32) -> Option<Option<Since>> {
    if let Some(y) = w.strip_prefix("since") {
        let y: i32 = y.trim().parse().ok()?;
        return (y >= y0).then(|| Some(Since::year(y.abs_diff(y0) as usize)));
    }
    let rest = w.strip_prefix("trend")?;
    if rest == "off" {
        return Some(None);
    }
    Span::parse(rest).map(|s| Some(s.into()))
}

/// Whether a measure has a trend: those that colour by an amount that can
/// rise and fall in proportion (the table's `trend`). The market areas are no
/// amount; the way to market and the deposits are, but their change is a road
/// or a pit, which the plain view shows; when town ground joined does not
/// change. The traffic's ribbons are not coloured by change (the build notes
/// say why).
pub fn trends(kind: M) -> bool {
    kind.trends()
}

/// What a measure's change is called and how it lies: its own Trend where
/// the table gives one, or else, for a measure with a figure at each square
/// or town that can be washed in colour (reach, workers on the land), the
/// figure itself over the land.
pub struct How {
    pub what: String,
    pub lead: String,
    pub soft: f32,
    pub lie: crate::overlay::measure::TrendLie,
}

pub fn how(kind: M, label: &str, year: i32, y0: i32, by_town: bool) -> How {
    match kind.row().trend.as_ref() {
        Some(t) => How { what: (t.what)(label), lead: (t.lead)(label, year, y0, by_town), soft: t.soft, lie: t.lie },
        None => How {
            what: kind.row().term.to_string(),
            lead: format!("{} at each square in {year} against {y0}", kind.row().term),
            soft: 0.5,
            lie: crate::overlay::measure::TrendLie::Land,
        },
    }
}

/// A measure's figures in year `k` where the table gives it no Trend of its own: each square's
/// (`at`), else each town's (`town`).
fn plain_figures(r: &Replay, k: usize, kind: M, which: usize) -> Option<Figures> {
    let row = kind.row();
    if let Some(at) = row.at {
        let cells: Vec<Option<f32>> = (0..r.n).map(|c| if land(r, c) { at(r, k, which, c) } else { None }).collect();
        return cells.iter().any(|v| v.is_some()).then(|| Figures { cells, towns: vec![None; r.header.towns.len()], on_town_ground: false });
    }
    let town = row.town?;
    let towns: Vec<Option<f32>> = (0..r.header.towns.len()).map(|t| town(r, k, which, t)).collect();
    Some(Figures { cells: Vec::new(), towns, on_town_ground: false })
}

/// The change from `a` to `b` in the measure's own unit: the difference, or new or gone where
/// there was nothing at one end.
pub fn diff(a: Option<f32>, b: Option<f32>) -> Change {
    let some = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0);
    match (some(a), some(b)) {
        (Some(a), Some(b)) => Change::Rate(b - a),
        (None, Some(_)) => Change::New,
        (Some(_), None) => Change::Gone,
        (None, None) => Change::Nothing,
    }
}

/// Under this, the scale's ends never stand: a calm island, whose figures
/// move a few tenths of a per cent a year, is painted pale and not in loud
/// colours stretched over its noise. In per cent a year.
pub const LEAST_END: f32 = 0.5;

/// The movers are towns of at least this many people living in them at the
/// span's start, so that a hamlet's doubling does not lead, nor a town
/// founded a few years before (island 7's Oakbury, 383 people in 1890 and
/// 3,982 in 1900); a town that empties is among them, being one that was a
/// town (the build notes, "The floor").
pub const FLOOR_PEOPLE: f32 = 2000.0;

/// How many towns the movers name each way.
pub const MOVERS: usize = 3;

/// What became of one square or one town over the span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// nothing there at either end
    Nothing,
    /// in per cent a year
    Rate(f32),
    /// nothing there at the span's start, something now
    New,
    /// something there at the span's start, nothing now
    Gone,
}

/// The rate from `a` to `b` over `years`, in per cent a year, compounded: a
/// figure that doubles in ten years reads 7.2. A figure of nothing (none, or
/// nought) at one end is new or gone, never an endless rate.
pub fn rate(a: Option<f32>, b: Option<f32>, years: usize) -> Change {
    let some = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0);
    match (some(a), some(b)) {
        (Some(a), Some(b)) => {
            // The ratio may overflow f32 even when its fifth root fits.
            // A small annual change can also round back to 1 before subtraction.
            let factor = (b as f64 / a as f64).powf(1.0 / years.max(1) as f64);
            Change::Rate(((factor - 1.0) * 100.0) as f32)
        }
        (None, Some(_)) => Change::New,
        (Some(_), None) => Change::Gone,
        (None, None) => Change::Nothing,
    }
}

/// One view's figures in one year, in its own measure.
pub struct Figures {
    /// each square's figure, where the view goes square by square (rent,
    /// residents, a good of the land); empty where it goes by towns
    pub cells: Vec<Option<f32>>,
    /// each town's figure: its own (wages, prices, what it made), or its
    /// squares' together (residents, all of them; rent, the mean of its market's)
    pub towns: Vec<Option<f32>>,
    /// where it goes by towns, whether each town's figure lies on its own
    /// ground only (a good of the works) or over its whole market area
    pub on_town_ground: bool,
}

/// The figures of year `k` a view's trend is reckoned from (the table's
/// `Trend::figures`). None where the view has no trend or the year shows nothing.
pub fn figures(r: &Replay, k: usize, kind: M, which: usize) -> Option<Figures> {
    if k >= r.filled.min(r.ny) {
        return None;
    }
    match kind.row().trend.as_ref() {
        Some(t) => (t.figures)(r, k, which),
        None if trends(kind) => plain_figures(r, k, kind, which),
        None => None,
    }
}

/// What became of each square and each town of a view over the span to year `k`.
#[derive(Clone, Debug, PartialEq)]
pub struct TrendMap {
    pub since: Since,
    /// the year counted since, as an index
    pub from: usize,
    /// a change for every square: its own where the view goes square by
    /// square, else its market town's (a good of the works: on the town's own
    /// ground only); Nothing at sea
    pub cells: Vec<Change>,
    pub towns: Vec<Change>,
    /// whether the view goes town by town, and so its scale is the towns'
    pub by_town: bool,
}

/// The change of a view to year `k` since a year. None before the year
/// counted since is held, or where the view has no change or shows nothing in
/// year `k`.
pub fn trend_map(r: &Replay, k: usize, kind: M, which: usize, since: impl Into<Since>) -> Option<TrendMap> {
    let since = since.into();
    if !trends(kind) {
        return None;
    }
    let from = since.first(k)?;
    let now = figures(r, k, kind, which)?;
    // a good not made at the span's start has no figures then: every town's making of it is new
    let then = figures(r, from, kind, which).unwrap_or(Figures { cells: vec![None; now.cells.len()], towns: vec![None; now.towns.len()], on_town_ground: now.on_town_ground });
    let n = k - from;
    let change = |a: Option<f32>, b: Option<f32>| if since.own { diff(a, b) } else { rate(a, b, n) };
    let towns: Vec<Change> = (0..now.towns.len()).map(|t| change(then.towns.get(t).copied().flatten(), now.towns[t])).collect();
    let by_town = now.cells.is_empty();
    let mut cells = vec![Change::Nothing; r.n];
    if by_town {
        let works = now.on_town_ground;
        for c in (0..r.n).filter(|&c| land(r, c)) {
            let Some(t) = market(r, k, c) else { continue };
            // a good of the works is each town's over its own ground, as the plain view lays it
            if works && !(town_ground(r, k, c) || r.header.towns.get(t).is_some_and(|tw| tw.node == c)) {
                continue;
            }
            cells[c] = towns.get(t).copied().unwrap_or(Change::Nothing);
        }
    } else {
        for c in (0..r.n).filter(|&c| land(r, c)) {
            cells[c] = change(then.cells.get(c).copied().flatten(), now.cells[c]);
        }
    }
    Some(TrendMap { since, from, cells, towns, by_town })
}

impl TrendMap {
    /// The rates the scale is taken over: the towns' where the view goes by
    /// towns, the squares' where it goes by squares.
    pub fn rates(&self) -> Vec<f32> {
        let of = if self.by_town { &self.towns } else { &self.cells };
        of.iter().filter_map(|c| if let Change::Rate(v) = c { Some(*v) } else { None }).collect()
    }

    /// How many squares are new and gone.
    pub fn new_and_gone(&self) -> (usize, usize) {
        let of = if self.by_town { &self.towns } else { &self.cells };
        (of.iter().filter(|c| **c == Change::New).count(), of.iter().filter(|c| **c == Change::Gone).count())
    }
}

/// Year `k`'s own ends of a view's trend: even about nought, each as far out
/// as the rate the twentieth part of the squares or towns lie beyond on either
/// side together (`ranges::trimmed`), never nearer than `LEAST_END`.
pub fn trend_ends(r: &Replay, k: usize, kind: M, which: usize, since: impl Into<Since>) -> Option<Ends> {
    let since = since.into();
    let m = trend_map(r, k, kind, which, since)?;
    let mut size: Vec<f32> = m.rates().into_iter().map(f32::abs).collect();
    size.sort_by(f32::total_cmp);
    // (in a measure's own unit there is no calm to keep pale: the ends stand where the changes do)
    let least = if since.own { 1e-6 } else { LEAST_END };
    let b = ranges::trimmed(&size).map_or(least, |(_, hi)| hi.max(least));
    Some(Ends { lo: -b, hi: b })
}

/// A town that rose or fell, with its rate in per cent a year.
#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub town: usize,
    pub name: String,
    pub rate: f32,
}

/// The towns rising fastest and falling fastest by the view's own measure,
/// `MOVERS` each way, of those with `FLOOR_PEOPLE` living in them at the
/// span's start. A town new in the span, or gone, has no rate and is not
/// among them.
pub fn movers(r: &Replay, m: &TrendMap) -> (Vec<Mover>, Vec<Mover>) {
    let people = |j: usize, t: usize| r.town_urban.get(j * r.n_towns + t).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
    let mut rated: Vec<(usize, f32)> = (0..m.towns.len())
        .filter(|&t| people(m.from, t) >= FLOOR_PEOPLE)
        .filter_map(|t| if let Change::Rate(v) = m.towns[t] { Some((t, v)) } else { None })
        .collect();
    rated.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mover = |&(t, v): &(usize, f32)| Mover { town: t, name: town_name(r, t).to_string(), rate: v };
    let rising: Vec<Mover> = rated.iter().filter(|x| x.1 > 0.0).take(MOVERS).map(mover).collect();
    let falling: Vec<Mover> = rated.iter().rev().filter(|x| x.1 < 0.0).take(MOVERS).map(mover).collect();
    (rising, falling)
}

/// A rate in words: "+7.2%", "-0.4%", "+5%", "0%".
pub fn rate_words(v: f32) -> String {
    if !v.is_finite() {
        "—".to_string()
    } else if v == 0.0 {
        "0%".to_string()
    } else if v.abs() < 0.001 {
        // The movers list should never describe a rising or falling town as flat, and a
        // number on the screen is written in digits, never with an exponent.
        if v > 0.0 { "+<0.001%".to_string() } else { "-<0.001%".to_string() }
    } else if v.abs() < 0.01 {
        let places = (-v.abs().log10()).ceil() as usize;
        format!("{v:+.places$}").trim_end_matches('0').to_string() + "%"
    } else if v.abs() >= 99.5 {
        format!("{v:+.0}%")
    } else if v.abs() < 0.995 {
        // a quarter per cent on a calm scale's marks is written as it is
        format!("{v:+.2}").trim_end_matches('0').to_string() + "%"
    } else {
        format!("{v:+.1}").trim_end_matches(".0").to_string() + "%"
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, rate, rate_words};

    #[test]
    fn small_changes_keep_their_direction_in_the_legend() {
        assert_eq!(rate_words(0.0), "0%");
        assert_eq!(rate_words(0.02), "+0.02%");
        assert_eq!(rate_words(-0.003), "-0.003%");
        let next = 1.0 + f32::EPSILON;
        let Change::Rate(rise) = rate(Some(1.0), Some(next), 30) else { panic!() };
        let Change::Rate(fall) = rate(Some(next), Some(1.0), 30) else { panic!() };
        assert!(rise > 0.0 && rate_words(rise).starts_with('+'));
        assert!(fall < 0.0 && rate_words(fall).starts_with('-'));
        // the smallest in digits, with no exponent, and no zero left trailing
        assert_eq!((rate_words(rise), rate_words(fall)), ("+<0.001%".to_string(), "-<0.001%".to_string()));
        assert_eq!((rate_words(0.0099), rate_words(0.0012), rate_words(-0.005)), ("+0.01%".to_string(), "+0.001%".to_string(), "-0.005%".to_string()));
    }

    #[test]
    fn large_ratios_can_have_finite_annual_rates() {
        let Change::Rate(v) = rate(Some(1e-30), Some(1e30), 30) else { panic!() };
        assert!((v - 9900.0).abs() < 0.01);
    }
}
