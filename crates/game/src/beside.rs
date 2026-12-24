//! The histories beside the played one: the region without the player's edits, and the coin
//! histories, in which nothing was changed but one coin.
//!
//! The first answers what an edit did. The others answer how much of that means anything:
//! any two histories part by themselves, and the shade on a graph is as wide as a handful of
//! them have parted by then.
//!
//! They run on one thread in what is left of the computer. While the player lets the game
//! rest they have all of it, and otherwise a lot of threads of their own, a quarter of what
//! there is. They go in step, a month at a time, never beyond the played history, so that
//! every month of the shade is made of all of them.

use crate::cellar::Told;
use crate::inside::{Inside, Source, lock, now};
use crate::line::Line;
use crate::{History, HistoryId, HistoryWhat};
use base::*;
use rayon::prelude::*;
use record::{Figure, Sight, twins};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use world::Waiting;

const LONG: Duration = Duration::from_secs(3600);
/// A shade nobody has asked for in this time is no longer kept up.
const ASKED: Duration = Duration::from_secs(20);

/// What the played history's thread asks of this one.
pub(crate) enum Ask { Begin(Vec<History>), Stop, Keep }

struct Side {
    line: Line,
    /// The last day that was kept.
    kept: Option<Day>,
}

pub(crate) fn run(inside: Arc<Inside>) {
    let mut sides: Vec<Side> = Vec::new();
    while !inside.is_ending() {
        let asks = std::mem::take(&mut *lock(&inside.asks));
        for ask in asks {
            match ask {
                Ask::Begin(histories) => {
                    stop(&inside, &mut sides);
                    sides = begin(&inside, histories);
                }
                Ask::Stop => stop(&inside, &mut sides),
                Ask::Keep => keep(&inside, &mut sides),
            }
        }
        for s in &sides { inside.answer(Source::Present(s.line.history.id), &s.line.world); }
        shades(&inside);
        match next_month(&inside, &sides) {
            Some(until) => live_until(&inside, &mut sides, until),
            None => { inside.beside.wait(LONG); }
        }
    }
    keep(&inside, &mut sides);
}

/// Nobody watches these being made ready, and only the end of the game stops it.
struct Quiet<'a>(&'a Inside);
impl Waiting for Quiet<'_> {
    fn stage(&self, _: Said, _: f32) {}
    fn stop(&self) -> bool { self.0.is_ending() }
}

/// Fetches each history from the kept year before it parts, or from where it was left.
fn begin(inside: &Arc<Inside>, histories: Vec<History>) -> Vec<Side> {
    let by = inside.end_of(inside.played()).unwrap_or(inside.first_day());
    let told = inside.told();
    // Read before the work is split: several threads of one lot must not wait for each other
    // over the one ground they all need.
    inside.cellar.ground();
    let one = |history: History| {
        if inside.is_ending() { return None; }
        let line = match inside.cellar.start(inside.root, inside.first_day(), &history, by, &told) {
            Some(start) => Line::go_on(inside, history, start),
            None => Line::begin(inside, history, &Quiet(inside)).ok()?,
        };
        Some(Side { line, kept: None })
    };
    let sides: Vec<Option<Side>> = inside.hands.spare(|| histories.into_par_iter().map(one).collect());
    let sides: Vec<Side> = sides.into_iter().flatten().collect();
    for s in &sides { inside.lived_to(s.line.history.id, s.line.lived); }
    sides
}

fn stop(inside: &Inside, sides: &mut Vec<Side>) {
    if !sides.is_empty() { lock(&inside.standing).trouble = None; }
    for mut s in sides.drain(..) {
        // The scribe finishes first; otherwise it would put up what has just been taken down.
        s.line.settle();
        inside.drop_from_show(s.line.history.id);
        s.line.let_go();
    }
}

fn keep(inside: &Inside, sides: &mut [Side]) {
    for s in sides.iter_mut().filter(|s| !s.line.broken && s.kept != Some(s.line.lived)) {
        inside.hands.spare(|| s.line.leave(inside));
        s.kept = Some(s.line.lived);
    }
}

/// The end of the next month for whoever is furthest behind, once the played history has
/// come there.
fn next_month(inside: &Inside, sides: &[Side]) -> Option<Day> {
    let behind = sides.iter().filter(|s| !s.line.broken).map(|s| s.line.lived).min()?;
    let mut until = behind + 1;
    while !until.is_month_end() { until = until + 1; }
    (until <= inside.end_of(inside.played())?).then_some(until)
}

/// Lives all that are behind up to a day, side by side. Breaks off when the player has
/// something to ask, or wants the computer back.
fn live_until(inside: &Inside, sides: &mut [Side], until: Day) {
    let resting = inside.is_resting();
    let on_show = inside.on_show();
    let watched = sides.iter().any(|s| s.line.history.id == on_show);
    let go_on = || {
        let nothing_new = lock(&inside.asks).is_empty();
        let nobody_asks = !watched || !inside.is_asked(Source::Present(on_show));
        nothing_new && nobody_asks && !inside.is_ending() && (!resting || inside.is_resting())
    };
    let work = || {
        sides.par_iter_mut().filter(|s| !s.line.broken && s.line.lived < until).for_each(|s| {
            let years = s.line.history.what != HistoryWhat::Coin;
            while s.line.lived < until && go_on() {
                if s.line.live_a_day(inside, years).is_err() {
                    // It stays where it is. The played history has nothing to do with it.
                    lock(&inside.standing).trouble = Some(Said::new("game.trouble.beside").with(Arg::Day(s.line.lived)));
                    break;
                }
            }
        });
    };
    if resting { inside.hands.world(work) } else { inside.hands.spare(work) }
}

// ------------------------------------------------------------------------------------ the shade

/// What one of these histories has come to. Its sight says what number a thing has in it.
struct Seen { what: HistoryWhat, sight: Arc<Sight>, told: Told }

/// Works out anew every shade that is asked for and has fallen behind.
fn shades(inside: &Inside) {
    let Some(since) = lock(&inside.standing).compared_since else { return };
    let kinds: BTreeMap<HistoryId, HistoryWhat> = inside.game().histories.iter().filter(|h| h.what != HistoryWhat::Played).map(|h| (h.id, h.what)).collect();
    // One that has not come to the end of a month yet has no sight and is not counted.
    let seen: Vec<Seen> = lock(&inside.shown)
        .iter()
        .filter_map(|(id, s)| Some(Seen { what: *kinds.get(id)?, sight: s.sight.clone()?, told: s.told.clone() }))
        .collect();
    // As far as all of them have been written.
    let Some(written) = seen.iter().map(|s| s.told.until).min() else { return };
    let now = now();
    let behind: Vec<Figure> = {
        let mut shades = lock(&inside.shades);
        shades.retain(|_, s| now.duration_since(s.asked) < ASKED);
        shades.iter().filter(|(_, s)| s.worked_at != Some(written)).map(|(f, _)| *f).collect()
    };
    for figure in behind {
        let line = spread(&seen, figure, since);
        if let Some(s) = lock(&inside.shades).get_mut(&figure) { (s.line, s.worked_at) = (line, Some(written)); }
    }
}

/// The lowest and the highest that the compared history and its coin histories came to, in
/// every month since they parted. Of the compared one's months only those count that every
/// coin history has reached.
///
/// The figure is named as the compared history numbers it, and looked for in each of the
/// others by its key. A town that chance alone kept from being founded in one of them has no
/// shade: how far chance spreads it cannot be told from the rest.
fn spread(seen: &[Seen], figure: Figure, since: Day) -> Vec<(Day, f32, f32)> {
    let Some(without) = seen.iter().find(|s| s.what == HistoryWhat::Without) else { return Vec::new() };
    let coins: Option<Vec<(&Told, Figure)>> = seen
        .iter()
        .filter(|s| s.what == HistoryWhat::Coin)
        .map(|s| Some((&s.told, twins::figure(&without.sight, &s.sight, figure)?)))
        .collect();
    let Some(coins) = coins else { return Vec::new() };
    let Some(reached) = coins.iter().map(|(told, _)| told.until).min() else { return Vec::new() };
    let known = without.told.record.line(figure).into_iter().filter(|(day, _)| *day >= since && *day <= reached);
    let mut spread: BTreeMap<Day, (f32, f32)> = known.filter_map(|(day, v)| v.map(|v| (day, (v, v)))).collect();
    for (told, figure) in coins {
        for (day, v) in told.record.line(figure) {
            if let (Some(v), Some(s)) = (v, spread.get_mut(&day)) { *s = (s.0.min(v), s.1.max(v)); }
        }
    }
    spread.into_iter().map(|(day, (low, high))| (day, low, high)).collect()
}
