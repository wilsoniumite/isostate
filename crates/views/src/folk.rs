//! People, their moves, what they learn from whom, the works they are at, who looks for
//! work and who for hands, and where coin goes to be used.

use crate::colour::{self, Shades, solid, tint};
use crate::goods::sent;
use crate::lay::{self, LARGEST_DISC, LARGEST_SQUARE, Laid, across, nearness, top_of, wide};
use crate::numbers::{Numbers, fetch, shown, town_of};
use crate::places::{says_number, streets_at, town_at, works_near};
use crate::{Asked, ends, key};
use base::*;
use board::{Thing, WorksLine, WorksState};
use record::{ALL, At, MeasureId, Over, Scale};
use scene::{Colour, Disc, FlowLine, Layer};
use std::collections::BTreeMap;

/// People to the km² as a colour, and a disc for each town: the land and the towns are two
/// different things, and one colour for both would hide the towns.
pub(crate) fn people(asked: &Asked) -> Laid {
    let mut laid = lay::plain(asked, crate::Drawn::Ground);
    let towns: Vec<(TownId, f32)> = asked.sight.board.towns_alive().map(|(t, l)| (t, l.people as f32)).filter(|t| t.1 > 0.0).collect();
    if towns.is_empty() { return laid; }
    let top = top_of(towns.iter().map(|t| t.1), 3);
    let discs = towns
        .iter()
        .map(|(t, v)| Disc { at: asked.sight.board.towns[*t].middle, across: across(*v, top, LARGEST_DISC).max(3.0), square: false, ring: false, colour: colour::charcoal(0.55), of: Some(Thing::Town(*t)) })
        .collect();
    laid.layers.push(Layer::Discs { discs });
    laid.key.discs = key::sizes(top, |v| across(v, top, LARGEST_DISC));
    // The colour counts people to the km², and the discs count people.
    laid.key.sizes = Unit::Count;
    laid.key.empty_because = None;
    // Under a name stands how many live there, which is what one asks of a town.
    laid.towns = towns;
    laid
}

/// The colour counts country people alone. In the streets of a town one asks for those who live there.
pub(crate) fn says_people(asked: &Asked, at: Spot) -> Option<Said> {
    if asked.since().is_some() || asked.chosen.against { return says_number(asked, at); }
    if let Some(t) = streets_at(asked, at) { return Some(Said::new("view.says.town_people").with(Arg::Town(t)).with(Arg::Number(asked.sight.board.towns[t].people as f64, Unit::Count))); }
    let here = shown(asked, asked.view())?.ground(asked).get(asked.sight.land.tract_at(at)?.index()).copied().filter(|v| v.is_finite())?;
    Some(Said::new("view.says.country_people").with(Arg::Number(here as f64, Unit::PerSquareKm)))
}

// ---------------------------------------------------------------- arcs

/// Arcs are drawn until this share of the whole is shown, and no more of them than can be
/// told apart. What is left over is said in the key.
const SHOWN_AT_LEAST: f32 = 0.95;
const ARCS_AT_MOST: usize = 140;

/// An arc before it has a width.
pub(crate) struct Arc { pub from: Spot, pub to: Spot, pub much: f32, pub ink: Colour, pub of: Option<Thing> }

/// The largest arcs, wide where they set out and narrow where they come down, and how much
/// of the whole they are.
pub(crate) fn arcs(asked: &Asked, mut all: Vec<Arc>, key: &mut crate::KeyCard) -> Layer {
    all.retain(|a| a.much > 0.0 && a.from != a.to);
    all.sort_by(|a, b| b.much.total_cmp(&a.much).then((a.from, a.to).cmp(&(b.from, b.to))));
    let whole: f32 = all.iter().map(|a| a.much).sum();
    let top = top_of(all.iter().map(|a| a.much), 5);
    let closer = nearness(asked);
    let mut drawn = 0.0;
    let mut lines = Vec::new();
    for a in all.iter().take(ARCS_AT_MOST) {
        let w = wide(a.much, top, closer);
        if drawn >= whole * SHOWN_AT_LEAST || w < 0.45 { break; }
        drawn += a.much;
        lines.push(FlowLine { line: vec![a.from, a.to], wide: [w.max(1.0), (w * 0.35).max(0.7)], colour: a.ink, moving: true, arc: true, of: a.of });
    }
    key.shown = (whole > 0.0).then_some(drawn / whole);
    key.widths = key::sizes(top, |v| wide(v, top, closer));
    Layer::Flows { lines }
}

/// One arc for each pair of towns, by how many more went the one way than the other; and
/// arcs from the sea for those who came over it.
pub(crate) fn moving(asked: &Asked) -> Laid {
    let board = &asked.sight.board;
    let only = asked.chosen.town;
    let mut net: BTreeMap<(TownId, TownId), f32> = BTreeMap::new();
    let mut gained: BTreeMap<TownId, f32> = BTreeMap::new();
    for (from, to, n) in sent(asked, "moved", ALL) {
        if from < to { *net.entry((from, to)).or_default() += n; } else { *net.entry((to, from)).or_default() -= n; }
        *gained.entry(to).or_default() += n;
        *gained.entry(from).or_default() -= n;
    }
    let middle = |t: TownId| board.towns.get(t).map(|l| l.middle);
    let mut all: Vec<Arc> = net
        .iter()
        .filter_map(|((a, b), n)| {
            let (from, to) = if *n >= 0.0 { (*a, *b) } else { (*b, *a) };
            Some(Arc { from: middle(from)?, to: middle(to)?, much: n.abs(), ink: colour::loads(0.8), of: Some(Thing::Town(to)) })
        })
        .collect();
    let settlers = MeasureId::of("settlers").map(|id| fetch(asked.sight, asked.record, id, At::Region, asked.day)).unwrap_or_default();
    let shores = if settlers.is_empty() { Vec::new() } else { shores(asked) };
    let mut by_sea = false;
    for (t, n) in settlers.iter().filter_map(|(at, n)| town_of(*at).map(|t| (t, *n))) {
        if n <= 0.0 || only.is_some_and(|o| o != t) { continue; }
        let Some(at) = middle(t) else { continue };
        let Some(from) = shores.iter().copied().min_by(|a, b| a.far(at).total_cmp(&b.far(at))) else { continue };
        by_sea = true;
        *gained.entry(t).or_default() += n;
        all.push(Arc { from, to: at, much: n, ink: colour::blue_side(0.85), of: Some(Thing::Town(t)) });
    }
    if all.iter().all(|a| a.much <= 0.0) { return Laid::nothing(asked); }
    let mut laid = Laid::new(asked, Vec::new());
    let layer = arcs(asked, all, &mut laid.key);
    laid.layers.push(layer);
    laid.key.unit = Unit::Count;
    laid.key.kinds.push((Said::new("view.kind.moved"), colour::loads(1.0)));
    if by_sea { laid.key.kinds.push((Said::new("view.kind.from_sea"), colour::blue_side(1.0))); }
    laid.towns = gained.into_iter().collect();
    laid
}

/// Spots at the edge of the region where a ship can come in: open water, every ten
/// kilometres round.
fn shores(asked: &Asked) -> Vec<Spot> {
    let land = &asked.sight.land;
    let edge = &land.region.outline;
    let middle = edge.middle();
    let n = edge.0.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (edge.0[i], edge.0[(i + 1) % n]);
        let steps = (a.far(b) / 10_000.0).ceil().max(1.0) as usize;
        for k in 0..steps {
            // Looked at a little inside, since beyond the edge there is nothing to ask.
            let at = a.toward(b, k as f64 / steps as f64);
            let inside = at.toward(middle, 0.02);
            if land.tract_at(inside).is_some_and(|t| land.tracts[t].is_water()) { out.push(at); }
        }
    }
    out
}

/// Arcs from the town an idea came from to the town that learnt it, the newest darkest.
pub(crate) fn taught(asked: &Asked) -> Laid {
    let board = &asked.sight.board;
    let Some(idea) = asked.chosen.idea else { return Laid::nothing(asked) };
    let knows: Vec<(TownId, board::Known)> = board
        .towns_alive()
        .filter(|(t, _)| t.index() < board.known.rows() && idea.index() < board.known.columns())
        .map(|(t, _)| (t, board.known[(t, idea)]))
        .filter(|(_, k)| k.skill > 0.0 && k.since <= asked.day)
        .collect();
    if knows.is_empty() { return Laid::nothing(asked); }
    // What is older than the calendar was there on the first day, and who taught it is not written down anywhere.
    let began = asked.record.first().filter(|_| asked.sight.facts.ideas.get(idea).is_some_and(|i| i.year <= calendar::FIRST_YEAR));
    let old = |k: &board::Known| k.from.is_none() && began.is_some_and(|b| k.since < b);
    let years = knows.iter().filter(|(_, k)| !old(k)).map(|k| k.1.since.year() as f32);
    let (first, last) = (years.clone().fold(f32::INFINITY, f32::min), years.fold(f32::NEG_INFINITY, f32::max));
    let ends = (first, last.max(first + 1.0));
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let only = asked.chosen.town;
    let all = knows
        .iter()
        .filter(|(t, k)| only.is_none_or(|o| o == *t || k.from == Some(o)))
        .filter_map(|(t, k)| {
            let from = board.towns.get(k.from?)?.middle;
            // All as wide: one teaching is as much as another.
            Some(Arc { from, to: board.towns[*t].middle, much: 1.0, ink: shades.mark(k.since.year() as f32), of: Some(Thing::Town(*t)) })
        })
        .collect();
    let mut laid = Laid::new(asked, Vec::new());
    let layer = match arcs(asked, all, &mut laid.key) {
        Layer::Flows { mut lines } => {
            for l in &mut lines { l.wide = [2.6, 1.2]; }
            Layer::Flows { lines }
        }
        other => other,
    };
    laid.key.widths.clear();
    // A town that had it from nobody found it by itself: a ring round it. One that knew it of old has a small grey disc.
    let grey = colour::charcoal(0.6);
    let alone: Vec<&(TownId, board::Known)> = knows.iter().filter(|(_, k)| k.from.is_none()).collect();
    let discs = alone.iter().map(|(t, k)| {
        let (across, ring, colour) = if old(k) { (9.0, false, grey) } else { (18.0, true, shades.mark(k.since.year() as f32)) };
        Disc { at: board.towns[*t].middle, across, square: false, ring, colour, of: Some(Thing::Town(*t)) }
    });
    laid.layers = vec![layer, Layer::Discs { discs: discs.collect() }];
    laid.key.unit = Unit::Year;
    if first <= last { key::scale(&mut laid.key, &shades, ends, false, Unit::Year); }
    if let Some((_, k)) = alone.iter().find(|(_, k)| !old(k)) { laid.key.kinds.push((Said::new("view.kind.first_hand"), shades.mark(k.since.year() as f32))); }
    if let Some(b) = began.filter(|_| alone.iter().any(|(_, k)| old(k))) { laid.key.kinds.push((Said::new("view.kind.of_old").with(Arg::Year(b.year())), grey)); }
    laid.towns = knows.iter().map(|(t, k)| (*t, k.since.year() as f32)).collect();
    laid
}

/// Whom the people of a town hear: an arc from each town of which anything is told there, wide by how much, and
/// coloured by how old it is when it comes. Without a town, for every town the two of whom it hears most: the threads by
/// which the region hangs together.
pub(crate) fn hears(asked: &Asked) -> Laid {
    let board = &asked.sight.board;
    let only = asked.chosen.town;
    // As whoever trades has it. He has it first, and the others within the week.
    let trades = board::LivesOn::Business as usize;
    // Who hears, of whom, how much, and how many days old.
    let mut told: Vec<(TownId, TownId, f32, f32)> = Vec::new();
    for (t, _) in board.towns_alive().filter(|(t, _)| only.is_none_or(|o| o == *t)) {
        let Some(line) = board.hearing.towns.get(t) else { continue };
        let most = if only.is_some() { usize::MAX } else { 2 };
        told.extend(line.from.iter().filter(|e| e.days[trades].is_finite() && board.towns.get(e.town).is_some_and(|x| x.gone.is_none())).take(most).map(|e| (t, e.town, e.talk, e.days[trades].max(1.0))));
        // Those of whom he hears only through others.
        if only.is_some() {
            let more = board.towns_alive().filter(|(s, _)| *s != t && line.ear(*s).is_none()).filter_map(|(s, _)| Some((t, s, 0.0, board.news_takes(t, board::LivesOn::Business, s)?.max(1.0) as f32)));
            told.extend(more);
        }
    }
    let days = told.iter().map(|t| t.3);
    let (Some(first), Some(last)) = (days.clone().reduce(f32::min), days.reduce(f32::max)) else { return Laid::nothing(asked) };
    let ends = (first, last.max(first + 1.0));
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let all: Vec<Arc> = told
        .iter()
        .filter_map(|(t, from, talk, days)| Some(Arc { from: board.towns.get(*from)?.middle, to: board.towns[*t].middle, much: talk.max(1e-6), ink: shades.mark(*days), of: Some(Thing::Town(*from)) }))
        .collect();
    let mut laid = Laid::new(asked, Vec::new());
    // A thread for each, however little is told: that nothing comes from there would be wrong.
    let top = top_of(all.iter().map(|a| a.much), 3);
    let closer = nearness(asked);
    let lines = all.iter().map(|a| { let w = wide(a.much, top, closer).max(1.4); FlowLine { line: vec![a.from, a.to], wide: [w, (w * 0.45).max(0.9)], colour: a.ink, moving: true, arc: true, of: a.of } }).collect();
    laid.layers.push(Layer::Flows { lines });
    key::scale(&mut laid.key, &shades, ends, false, Unit::Days);
    // Under each name stands how many days its news takes; of a view of all, the part of what is heard there that comes from others.
    laid.towns = match only {
        Some(_) => told.iter().map(|t| (t.1, t.3)).collect(),
        None => Vec::new(),
    };
    laid
}

/// What a merchant of the chosen town has heard that a thing costs in each of the others. Laid beside what it does cost there, it
/// says how old his news is. Both are what was paid over a month: at the last market alone somebody may have given the price of a cartload for a handful.
pub(crate) fn price_told(asked: &Asked, _: Day) -> Numbers {
    let board = &asked.sight.board;
    let mut at = Vec::new();
    if let (Some(here), Some(ware)) = (asked.chosen.town, asked.chosen.ware) {
        for (t, _) in board.towns_alive() {
            let line = board.ware_heard(here, board::LivesOn::Business, t, ware);
            if let Some(p) = line.went_for() { at.push((At::Town(t), p.to_f64() as f32)); }
        }
        at.sort_by_key(|a| a.0);
    }
    Numbers { over: Over::Towns, unit: Unit::PoundsEach, scale: Scale::Ratio, at }
}

/// What the town under the pointer has to do with it.
pub(crate) fn says_hears(asked: &Asked, at: Spot) -> Option<Said> {
    let board = &asked.sight.board;
    let there = town_at(asked, at)?;
    let trades = board::LivesOn::Business as usize;
    let Some(here) = asked.chosen.town.filter(|t| *t != there) else {
        return Some(Said::new("view.says.hears_all").with(Arg::Town(there)).with(Arg::Number(board.hears_of_others(there), Unit::Share)));
    };
    let ear = board.hearing.towns.get(here)?.ear(there).filter(|e| e.days[trades].is_finite())?;
    let word = match ear.first {
        board::By::Passed => "view.says.hears.passed",
        board::By::Road => "view.says.hears.road",
        board::By::Trade => "view.says.hears.trade",
        board::By::Movers => "view.says.hears.movers",
        board::By::Told(_) => "view.says.hears.told",
        board::By::Wire(_) => "view.says.hears.wire",
    };
    let said = Said::new(word).with(Arg::Town(here)).with(Arg::Town(there)).with(Arg::Number((ear.days[trades].round() as f64).max(1.0), Unit::Days));
    Some(match ear.first { board::By::Told(g) | board::By::Wire(g) => said.with(Arg::Good(g)), _ => said })
}

/// For each town, the hunger that is most spoken of there: where it was, since when, for how many weeks, and how much of all talk comes from there. Its own,
/// if it had one as bad; or that of another town.
fn spoken_of(asked: &Asked) -> Vec<(TownId, board::Tale)> {
    let board = &asked.sight.board;
    let Some(food) = asked.sight.facts.want("food") else { return Vec::new() };
    let tale = |t: TownId| {
        let l = board.living.get(t)?;
        // As the most of them live.
        let lives = board::LIVINGS.into_iter().max_by(|a, b| l.lives[*a as usize].total_cmp(&l.lives[*b as usize]).then(b.cmp(a)))?;
        let tales = board.tales(t, Some(lives), board::Of::Want(food));
        let own = tales.iter().find(|x| x.town == t).map_or(0.0, |x| x.weeks);
        // A week of it at the least, or nobody would speak of it.
        let worse = |x: &&board::Tale| x.weeks >= 1.0 && (x.town == t || x.weeks > own + 1.0);
        let most = |x: &board::Tale| if x.town == t { 0.0 } else { x.share * x.weeks };
        tales.iter().filter(worse).max_by(|a, b| most(a).total_cmp(&most(b)).then(b.town.cmp(&a.town))).map(|x| (t, *x))
    };
    board.towns_alive().filter_map(|(t, _)| tale(t)).collect()
}

/// A fright on its way: a ring round each town that had a hunger, and an arc from there to every town in which that hunger
/// is the one most spoken of, both the darker the more weeks of a year it was short there. From week to week the arcs reach further, and in time they fade.
pub(crate) fn fright(asked: &Asked) -> Laid {
    let board = &asked.sight.board;
    let told = spoken_of(asked);
    if told.is_empty() { return Laid::nothing(asked); }
    let ends = (0.0, told.iter().map(|t| t.1.a_year() as f32).fold(4.0, f32::max));
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let mut laid = Laid::new(asked, Vec::new());
    let top = told.iter().filter(|(t, x)| *t != x.town).map(|t| t.1.share as f32).fold(1e-6, f32::max);
    let closer = nearness(asked);
    let lines: Vec<FlowLine> = told
        .iter()
        .filter(|(t, x)| *t != x.town)
        .filter_map(|(t, x)| {
            let ends = vec![board.towns.get(x.town)?.middle, board.towns.get(*t)?.middle];
            // As wide as they are heard there.
            let w = wide(x.share as f32, top, closer).max(1.6);
            Some(FlowLine { line: ends, wide: [w, (w * 0.45).max(0.9)], colour: shades.mark(x.a_year() as f32), moving: true, arc: true, of: Some(Thing::Town(x.town)) })
        })
        .collect();
    if !lines.is_empty() { laid.layers.push(Layer::Flows { lines }); }
    // Wherever a hunger was of which anybody speaks, though they may speak there of a worse one that was elsewhere.
    let mut there: Vec<(TownId, f64)> = Vec::new();
    for (_, x) in &told {
        match there.iter_mut().find(|t| t.0 == x.town) { Some(t) => t.1 = t.1.max(x.a_year()), None => there.push((x.town, x.a_year())) }
    }
    let ring = |(t, weeks): &(TownId, f64)| Some(Disc { at: board.towns.get(*t)?.middle, across: 24.0, square: false, ring: true, colour: shades.mark(*weeks as f32), of: Some(Thing::Town(*t)) });
    laid.key.kinds.push((Said::new("view.kind.own_hunger"), shades.mark(ends.1)));
    laid.layers.push(Layer::Discs { discs: there.iter().filter_map(ring).collect() });
    key::scale(&mut laid.key, &shades, ends, false, Unit::Weeks);
    laid.towns = board.towns_alive().map(|(t, _)| (t, board.living.get(t).map_or(0.0, |l| l.larder.fears))).collect();
    laid
}

/// Of the town under the pointer: whose hunger they speak of there.
pub(crate) fn says_fright(asked: &Asked, at: Spot) -> Option<Said> {
    let there = town_at(asked, at)?;
    let fears = Arg::Number(asked.sight.board.living.get(there)?.larder.fears as f64, Unit::Weeks);
    Some(match spoken_of(asked).into_iter().find(|x| x.0 == there) {
        Some((t, x)) if t == x.town => Said::new("view.says.fright.own").with(Arg::Town(t)).with(fears).with(Arg::Year(x.since.year())),
        Some((t, x)) => Said::new("view.says.fright.told").with(Arg::Town(t)).with(fears).with(Arg::Town(x.town)).with(Arg::Year(x.since.year())),
        None => Said::new("view.says.fright.none").with(Arg::Town(there)).with(fears),
    })
}

// ---------------------------------------------------------------- works

/// The trades of works in six lots. A family that somebody adds later falls among the rest.
const LOTS: [&str; 6] = ["view.lot.mines", "view.lot.food", "view.lot.cloth", "view.lot.metal", "view.lot.fuel", "view.lot.other"];
/// Slate for what is dug, straw for food, rose for cloth, umber for metal, plum for heat
/// and acids, sky for the rest.
const LOT_TINTS: [usize; 6] = [5, 0, 1, 4, 3, 2];

pub(crate) fn lot_of(all: &facts::Catalogue, w: &WorksLine) -> usize {
    if w.lode.is_some() { return 0; }
    let Some(recipe) = w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month)).and_then(|o| all.recipes.get(o.recipe)) else { return 5 };
    if recipe.digs.is_some() { return 0; }
    let Some(good) = recipe.makes.first().and_then(|m| all.goods.get(m.0)) else { return 5 };
    lot_of_family(&good.family)
}
pub(crate) fn lot_of_family(family: &str) -> usize {
    match family {
        "ore" => 0,
        "food" => 1,
        "cloth" => 2,
        "metal" | "machine" | "vehicle" => 3,
        "fuel" | "chemical" => 4,
        _ => 5,
    }
}
pub(crate) fn lot_name(lot: usize) -> &'static str { LOTS[lot.min(5)] }

/// The small works of one lot in a town, which have no ground of their own: one square for all of them.
struct Workshops { town: TownId, lot: usize, hands: f32, at: Spot, across: f32 }

/// The works as the map has them. Those on ground of their own: where, how many points across, which lot, whether they stand still; the largest
/// first, so that the small ones lie on top. `all` is how large those of each town are together, and `top` what the largest square stands for.
struct Squares { on_ground: Vec<(Spot, f32, usize, bool, WorksId)>, shops: Vec<Workshops>, all: BTreeMap<TownId, f32>, top: f32 }

fn squares(asked: &Asked) -> Squares {
    let sight = asked.sight;
    let only = asked.good();
    let mine = |w: &WorksLine| only.is_none_or(|g| w.makes.iter().any(|o| sight.facts.recipes.get(o.recipe).is_some_and(|r| r.makes.iter().any(|m| m.0 == g))));
    let stands = |w: &WorksLine| !matches!(w.state, WorksState::Gone | WorksState::Rising);
    let mut on_ground: Vec<(Spot, f32, usize, bool, WorksId)> = Vec::new();
    // How large they are, and how many work there.
    let mut in_town: BTreeMap<(TownId, usize), (f32, f32)> = BTreeMap::new();
    let mut all: BTreeMap<TownId, f32> = BTreeMap::new();
    let large = |w: &WorksLine| match asked.chosen.count {
        crate::Count::Usual => w.hands,
        crate::Count::Tonnes => crate::gate::gate(&sight.facts, &sight.board, w).tonnes() as f32,
        crate::Count::Pounds => crate::gate::gate(&sight.facts, &sight.board, w).pounds() as f32,
    };
    for (id, w) in sight.board.works.iter().filter(|(_, w)| stands(w) && mine(w)) {
        let (lot, size) = (lot_of(&sight.facts, w), large(w));
        *all.entry(w.town).or_default() += size;
        match w.site.and_then(|s| sight.land.sites.get(s)) {
            Some(site) => on_ground.push((site.edge.middle(), size, lot, matches!(w.state, WorksState::Cold | WorksState::Derelict), id)),
            None => { let sum = in_town.entry((w.town, lot)).or_default(); *sum = (sum.0 + size, sum.1 + w.hands); }
        }
    }
    let top = top_of(on_ground.iter().map(|w| w.1).chain(in_town.values().map(|s| s.0)), 8);
    on_ground.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.4.cmp(&b.4)));
    on_ground.iter_mut().for_each(|w| w.1 = across(w.1, top, LARGEST_SQUARE).max(3.5));
    let mut shops = Vec::new();
    let mut row: Option<(TownId, f64)> = None;
    for ((town, lot), (n, hands)) in &in_town {
        let size = across(*n, top, LARGEST_SQUARE);
        let Some(t) = sight.board.towns.get(*town).filter(|_| size >= 2.0) else { continue };
        // Side by side under the middle of the town, so many points from one to the next.
        let along = match row { Some((of, x)) if of == *town => x, _ => 0.0 };
        let (x, y) = t.middle.m();
        let step = asked.metres_a_point;
        let at = Spot::from_m(x + (along + size as f64 / 2.0) * step, y - (LARGEST_SQUARE as f64 * 0.6) * step);
        row = Some((*town, along + size as f64 + 2.0));
        shops.push(Workshops { town: *town, lot: *lot, hands: *hands, at, across: size });
    }
    Squares { on_ground, shops, all, top }
}

/// A square for each works on its own ground. The small ones that have none are one square
/// for each lot, in a row under the middle of their town.
pub(crate) fn works(asked: &Asked) -> Laid {
    let Squares { on_ground, shops, all, top } = squares(asked);
    if all.is_empty() { return Laid::nothing(asked); }
    let mut there = [false; 6];
    let mut squares = Vec::new();
    // The small ones first, so that a large works is never hidden by a row of shops.
    for s in shops {
        there[s.lot] = true;
        squares.push(Disc { at: s.at, across: s.across, square: true, ring: false, colour: tint(LOT_TINTS[s.lot], 0.8), of: Some(Thing::Town(s.town)) });
    }
    for (at, across, lot, cold, id) in on_ground {
        there[lot] = true;
        squares.push(Disc { at, across, square: true, ring: cold, colour: tint(LOT_TINTS[lot], 0.96), of: Some(Thing::Works(id)) });
    }
    let mut laid = Laid::new(asked, vec![Layer::Discs { discs: squares }]);
    laid.key.unit = match asked.chosen.count { crate::Count::Usual => Unit::Count, crate::Count::Tonnes => Unit::TonnesAYear, crate::Count::Pounds => Unit::PoundsAYear };
    laid.key.sizes = laid.key.unit;
    laid.key.discs = key::sizes(top, |v| across(v, top, LARGEST_SQUARE));
    laid.key.kinds = (0..6).filter(|l| there[*l]).map(|l| (Said::new(LOTS[l]), tint(LOT_TINTS[l], 1.0))).collect();
    laid.towns = all.into_iter().collect();
    laid
}

/// Of the square under the pointer: the works that stands there, or the workshops of its lot in that town. Where two lie on one another it is the upper.
pub(crate) fn says_works(asked: &Asked, at: Spot) -> Option<Said> {
    let inside = |middle: Spot, across: f32| { let ((x, y), (a, b)) = (at.m(), middle.m()); (x - a).abs().max((y - b).abs()) <= across as f64 / 2.0 * asked.metres_a_point };
    let Squares { on_ground, shops, .. } = squares(asked);
    let works = on_ground.iter().rev().find(|w| inside(w.0, w.1)).map(|w| w.4);
    if works.is_none() && let Some(s) = shops.iter().find(|s| inside(s.at, s.across)) {
        return Some(Said::new("view.says.workshops").with(Arg::Town(s.town)).with(Arg::Phrase(Word::new(LOTS[s.lot]))).with(Arg::Number(s.hands as f64, Unit::Count)));
    }
    let id = works.or_else(|| works_near(asked, at))?;
    let w = &asked.sight.board.works[id];
    Some(Said::new("view.says.works").with(Arg::Works(id)).with(Arg::Number(w.hands as f64, Unit::Count)).with(Arg::Number(w.busy as f64, Unit::Share)))
}

/// People without work as a colour, and a ring for places without people: hours that were
/// asked for in vain, counted as people who work as long as others there do. Less than a day's work for one is no place.
pub(crate) fn looking(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let mut laid = lay::plain(asked, crate::Drawn::Ground);
    let wanted: Vec<(TownId, f32)> = sight.board.towns_alive().filter_map(|(t, _)| Some((t, sight.places_open(t)? as f32))).filter(|w| w.1 >= 1.0).collect();
    if wanted.is_empty() { return laid; }
    let top = top_of(wanted.iter().map(|w| w.1), 3);
    let rings = wanted
        .iter()
        .map(|(t, v)| Disc { at: sight.board.towns[*t].middle, across: across(*v, top, LARGEST_DISC * 0.8), square: false, ring: true, colour: colour::blue_side(0.95), of: Some(Thing::Town(*t)) })
        .filter(|d| d.across >= 3.0)
        .collect();
    laid.layers.push(Layer::Discs { discs: rings });
    laid.key.discs = key::sizes(top, |v| across(v, top, LARGEST_DISC * 0.8));
    // The colour is a share, and the rings are places for so many people.
    laid.key.sizes = Unit::Count;
    laid.key.kinds.push((Said::new("view.kind.places"), colour::blue_side(1.0)));
    laid.key.empty_because = None;
    laid
}

// ---------------------------------------------------------------- banks

/// The banks of a town together: what savers have there, what is lent, and what they ask for a venture loan: the mean of those who make any, by how much each has lent.
/// An attorney lends nothing himself, and many a bank lends on what is safe alone; where there is nobody else it is none, and not nought.
#[derive(Clone, Copy, Default)]
struct Banks { saved: f32, lent: f32, asks: Option<f32> }

fn banks(asked: &Asked) -> BTreeMap<TownId, Banks> {
    let mut all: BTreeMap<TownId, (Banks, f32)> = BTreeMap::new();
    for b in asked.sight.board.banks.rows().iter().filter(|b| b.gone.is_none()) {
        let lent = b.lent.to_f64() as f32;
        let (row, by) = all.entry(b.town).or_default();
        row.saved += b.owes_savers.to_f64() as f32;
        row.lent += lent;
        if !b.serves() || b.asks[1] <= 0.0 { continue; }
        // One that has lent nothing yet asks something all the same.
        let weight = lent.max(1.0);
        row.asks = Some((row.asks.unwrap_or(0.0) * *by + b.asks[1] * weight) / (*by + weight));
        *by += weight;
    }
    all.into_iter().map(|(t, (row, _))| (t, row)).collect()
}

/// A disc for what is lent, a ring for what is saved: where the ring is the larger, coin
/// leaves for somewhere else. The ink of the disc is what a venture loan costs there, and grey where nobody makes one.
pub(crate) fn lending(asked: &Asked) -> Laid {
    let all = banks(asked);
    let ends = ends::of_values(all.values().filter_map(|b| b.asks), false, 0.0).map(|(lo, hi)| (lo.min(hi - 0.005), hi));
    let shades = Shades::new(asked.view().hooks.inks, ends.unwrap_or_default(), false);
    let grey = colour::charcoal(0.4);
    let top = top_of(all.values().flat_map(|b| [b.saved, b.lent]), 4);
    let mut discs = Vec::new();
    for (t, b) in &all {
        let Some(at) = asked.sight.board.towns.get(*t).map(|l| l.middle) else { continue };
        let of = Some(Thing::Town(*t));
        if b.lent > 0.0 { discs.push(Disc { at, across: across(b.lent, top, LARGEST_DISC).max(3.0), square: false, ring: false, colour: b.asks.map_or(grey, |rate| solid(shades.of(rate), 0.88)), of }); }
        if b.saved > 0.0 { discs.push(Disc { at, across: across(b.saved, top, LARGEST_DISC).max(3.0), square: false, ring: true, colour: colour::charcoal(0.9), of }); }
    }
    if discs.is_empty() { return Laid::nothing(asked); }
    let mut laid = Laid::new(asked, vec![Layer::Discs { discs }]);
    if let Some(ends) = ends {
        key::scale(&mut laid.key, &shades, ends, false, Unit::ShareAYear);
        laid.key.kinds.push((Said::new("view.kind.lent"), shades.mark(ends.1)));
    }
    if all.values().any(|b| b.lent > 0.0 && b.asks.is_none()) { laid.key.kinds.push((Said::new("view.kind.lent_safe"), grey)); }
    laid.key.kinds.push((Said::new("view.kind.saved"), colour::charcoal(1.0)));
    laid.key.discs = key::sizes(top, |v| across(v, top, LARGEST_DISC));
    laid.key.sizes = Unit::Pounds;
    laid.towns = all.iter().filter_map(|(t, b)| Some((*t, b.asks?))).collect();
    laid
}

pub(crate) fn says_lending(asked: &Asked, at: Spot) -> Option<Said> {
    let town = town_at(asked, at)?;
    let b = banks(asked).get(&town).copied()?;
    let pounds = |v: f32| Arg::Number(v as f64, Unit::Pounds);
    let said = Said::new(if b.asks.is_some() { "view.says.lending" } else { "view.says.lending_safe" }).with(Arg::Town(town)).with(pounds(b.saved)).with(pounds(b.lent));
    Some(match b.asks { Some(rate) => said.with(Arg::Number(rate as f64, Unit::ShareAYear)), None => said })
}
