//! Rivers, heights and slopes, rock, what a plot would cost, and ore: what is known, what
//! nobody has found, and how long it will last.

use crate::colour::{self, Inks, Shades, tint};
use crate::ground::{SOFT_TRACTS_M, by_tract};
use crate::lay::{self, LARGEST_DISC, Laid, THINNEST, WIDEST, across, nearness, thinned, top_of};
use crate::numbers::{Numbers, shown};
use crate::outlines::cross;
use crate::places::{known, mark_at};
use crate::{Asked, ends, key};
use base::*;
use board::{Power, Thing, What, WorksState};
use facts::{GroundKind, LoanKind, Medium, Task, Ware};
use land::{Reach, Wet};
use record::{At, Over, Scale};
use scene::{Colour, Disc, FlowLine, Layer};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- rivers

/// Cubic metres a second under which a stream is not drawn from afar.
const A_STREAM: f32 = 0.2;

/// The rivers with the water that is in them in this month of a usual year, dark where a
/// boat can load.
pub(crate) fn rivers(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let month = asked.day.month().0 as usize;
    let rows: Vec<(ReachId, &Reach, f32)> = sight.land.reaches.iter().map(|(id, r)| (id, r, r.flow[month])).filter(|r| r.2 > A_STREAM).collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    let top = top_of(rows.iter().map(|r| r.2), 5);
    let closer = nearness(asked);
    // A river a hundred times as full is ten times as wide on the map: by the plain amount
    // all but the last stretch would vanish.
    let width = |v: f32| (WIDEST * 0.8 * closer * (v / top).sqrt()).min(WIDEST * 1.4);
    let mut lines: Vec<FlowLine> = rows
        .iter()
        .filter(|r| width(r.2) >= THINNEST)
        .map(|(id, r, v)| FlowLine { line: thinned(&r.line.0, asked.metres_a_point), wide: [width(*v); 2], colour: colour::hex(0x86b3dc, 0.9), moving: false, arc: false, of: Some(Thing::Reach(*id)) })
        .collect();
    // Where boats go lies over it, darker the more of their load they can carry now.
    let shades = Shades::new(Inks::Amount(1), (0.0, 1.0), false);
    // What they can load today, with the ice of this winter; on another day what they usually can.
    let today = asked.day == sight.day;
    let boats = |l: &ways::Link| l.water.filter(|_| today).map_or(l.boats[month], |w| w.today) as f32 / 255.0;
    for (id, l) in sight.ways.links.iter() {
        if l.closed.is_some_and(|c| c <= asked.day) || l.opened > asked.day { continue; }
        if sight.facts.way_kinds.get(l.kind).is_none_or(|k| k.medium != Medium::River) { continue; }
        let share = boats(l);
        let shut = today && l.water.is_some_and(|w| w.today == 0);
        if share <= 0.02 && !shut { continue; }
        if shut {
            lines.push(FlowLine { line: thinned(&l.line.0, asked.metres_a_point), wide: [2.2 * closer.sqrt(); 2], colour: ice(), moving: false, arc: false, of: Some(Thing::Link(id)) });
            continue;
        }
        lines.push(FlowLine { line: thinned(&l.line.0, asked.metres_a_point), wide: [2.2 * closer.sqrt(); 2], colour: shades.mark(0.4 + 0.6 * share), moving: true, arc: false, of: Some(Thing::Link(id)) });
    }
    let mut laid = Laid::new(asked, vec![Layer::Flows { lines }]);
    laid.key.unit = Unit::CubicMetresASecond;
    laid.key.sizes = laid.key.unit;
    laid.key.widths = key::sizes(top, width);
    laid.key.kinds = vec![(Said::new("view.kind.water"), colour::hex(0x86b3dc, 1.0)), (Said::new("view.kind.boats"), shades.mark(1.0))];
    if lines_of_ice(sight) { laid.key.kinds.push((Said::new("view.kind.ice"), ice())); }
    laid
}

/// Where the boats lie still.
fn ice() -> scene::Colour { colour::hex(0xdbe7f0, 1.0) }

fn lines_of_ice(sight: &record::Sight) -> bool { sight.ways.links.iter().any(|(_, l)| l.closed.is_none() && l.water.is_some_and(|w| w.today == 0)) }

/// The stretch of river one points at.
fn reach_at<'b>(asked: &'b Asked, at: Spot) -> Option<(ReachId, &'b Reach)> {
    let (id, far) = asked.sight.land.river_from(at)?;
    let reach = asked.sight.land.reaches.get(id)?;
    (far <= (reach.wide_m as f64).max(10.0 * asked.metres_a_point)).then_some((id, reach))
}

pub(crate) fn says_river(asked: &Asked, at: Spot) -> Option<Said> {
    let (_, r) = reach_at(asked, at)?;
    let number = |v: f32, unit: Unit| Arg::Number(v as f64, unit);
    Some(Said::new("view.says.river").with(number(r.flow[asked.day.month().0 as usize], Unit::CubicMetresASecond)).with(number(r.wide_m, Unit::Metres)).with(number(r.deep_m, Unit::Metres)))
}

/// Kilowatts in the fall of a stretch, over a usual year. A cubic metre of water weighs a
/// tonne, and falls as hard as this planet pulls.
fn falls_kw(asked: &Asked, r: &Reach) -> f32 {
    let mean = r.flow.iter().sum::<f32>() / 12.0;
    9.81 * asked.sight.facts.gravity as f32 * mean * r.fall_m.max(0.0)
}

/// Kilowatts that works take from a wheel, reckoned from what they make: the power each run
/// asks for, spread over the hours of a month.
fn wheel_kw(asked: &Asked, w: &board::WorksLine) -> f32 {
    let of = |o: &board::Output| {
        let r = asked.sight.facts.recipes.get(o.recipe)?;
        Some(o.a_month.to_f64().0 / r.makes.first()?.1.max(1e-12) * r.power_kwh)
    };
    (w.makes.iter().filter_map(of).sum::<f64>() / 730.0) as f32
}

/// How far a mill may stand from the river that turns it.
const BY_THE_RIVER_M: f64 = 1_500.0;

/// What the mills on each stretch take.
fn taken_kw(asked: &Asked) -> BTreeMap<ReachId, f32> {
    let mut taken: BTreeMap<ReachId, f32> = BTreeMap::new();
    for (id, w) in asked.sight.board.works.iter() {
        if w.power != Power::Water || matches!(w.state, WorksState::Gone | WorksState::Rising) { continue; }
        let Some(at) = lay::works_at(asked, id) else { continue };
        if let Some((reach, far)) = asked.sight.land.river_from(at) {
            if far <= BY_THE_RIVER_M { *taken.entry(reach).or_default() += wheel_kw(asked, w); }
        }
    }
    taken
}

/// Rivers as wide as the power in their fall, dark where mills use it.
pub(crate) fn river_power(asked: &Asked) -> Laid {
    let taken = taken_kw(asked);
    let rows: Vec<(ReachId, &Reach, f32)> = asked.sight.land.reaches.iter().map(|(id, r)| (id, r, falls_kw(asked, r))).filter(|r| r.2 >= 1.0).collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    let top = top_of(rows.iter().map(|r| r.2), 5);
    let closer = nearness(asked);
    let width = |v: f32| (WIDEST * closer * (v / top).sqrt()).min(WIDEST * 1.4);
    let ends = (0.0, 1.0);
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let lines = rows
        .iter()
        .filter(|r| width(r.2) >= THINNEST)
        .map(|(id, r, v)| {
            let used = taken.get(id).map_or(0.0, |t| (t / v).min(1.0));
            FlowLine { line: thinned(&r.line.0, asked.metres_a_point), wide: [width(*v); 2], colour: shades.mark(used), moving: false, arc: false, of: Some(Thing::Reach(*id)) }
        })
        .collect();
    let mut key = key::bare(asked);
    key::scale(&mut key, &shades, ends, false, Unit::Share);
    key.sizes = Unit::Kilowatts;
    key.widths = key::sizes(top, width);
    let all: f32 = rows.iter().map(|r| r.2).sum();
    let used: f32 = rows.iter().map(|r| taken.get(&r.0).map_or(0.0, |t| t.min(r.2))).sum();
    key.kinds = vec![(Said::new("view.kind.power_used").with(Arg::Number((used / all) as f64, Unit::Share)), shades.mark(1.0))];
    Laid { layers: vec![Layer::Flows { lines }], key, towns: Vec::new() }
}

pub(crate) fn says_river_power(asked: &Asked, at: Spot) -> Option<Said> {
    let (id, r) = reach_at(asked, at)?;
    let used = taken_kw(asked).get(&id).copied().unwrap_or(0.0);
    Some(Said::new("view.says.river_power").with(Arg::Number(falls_kw(asked, r) as f64, Unit::Kilowatts)).with(Arg::Number(used as f64, Unit::Kilowatts)))
}

// ---------------------------------------------------------------- the lie of the land

/// A number of every tract that is on land, straight from the ground.
fn of_the_ground(asked: &Asked, unit: Unit, scale: Scale, of: impl Fn(TractId, &land::Tract) -> Option<f32>) -> Numbers {
    let at = asked.sight.land.in_use().filter(|(_, t)| !t.is_water()).filter_map(|(id, t)| of(id, t).map(|v| (At::Tract(id), v))).collect();
    Numbers { over: Over::Tracts, unit, scale, at }
}

/// Lines of equal height over a tint that darkens upwards.
pub(crate) fn height(asked: &Asked) -> Laid {
    let numbers = of_the_ground(asked, Unit::Metres, Scale::Even, |_, t| Some(t.height_m));
    let Some(ends) = ends::of_values(numbers.at.iter().map(|a| a.1), false, 0.01) else { return Laid::nothing(asked) };
    let shades = Shades::new(asked.view().hooks.inks, ends, false);
    let values = by_tract(asked, &numbers);
    let mut key = key::bare(asked);
    key::scale(&mut key, &shades, ends, false, Unit::Metres);
    let steps = key.steps.clone();
    let tint = lay::ground_layer(&values, &shades, 700.0);
    let lines = Layer::Contours { by_tract: values, steps, colour: colour::hex(0x6b4a2f, 0.8) };
    Laid { layers: vec![tint, lines], key, towns: Vec::new() }
}

/// Under water the land knows its bed, which neither of these views colours: of the sea the one says how deep it is, and otherwise they say nothing.
pub(crate) fn says_height(asked: &Asked, at: Spot) -> Option<Said> {
    let under = asked.sight.land.under(at)?;
    match under.wet {
        Wet::Sea => return Some(Said::new("view.says.sea_deep").with(Arg::Number((-under.height_m).max(0.0) as f64, Unit::Metres))),
        Wet::Lake(_) => return None,
        Wet::Dry | Wet::River(_) => {}
    }
    Some(Said::new("view.says.height").with(Arg::Number(under.height_m as f64, Unit::Metres)).with(Arg::Number(under.slope as f64, Unit::Share)))
}

pub(crate) fn slope(asked: &Asked, _: Day) -> Numbers { of_the_ground(asked, Unit::Share, Scale::Even, |_, t| Some(t.slope)) }

/// Hours a year at full strength that the sun and the wind of a place would give a plant, by the
/// same rule by which whoever builds one there reckons (`land`), at the numbers a game begins with.
pub(crate) fn sun_power(asked: &Asked, _: Day) -> Numbers {
    let givens = Givens::default();
    of_the_ground(asked, Unit::Hours, Scale::Even, |id, _| Some(asked.sight.land.sun_hours(id, &givens) as f32))
}
pub(crate) fn wind_power(asked: &Asked, _: Day) -> Numbers {
    let givens = Givens::default();
    of_the_ground(asked, Unit::Hours, Scale::Even, |id, _| Some(asked.sight.land.wind_hours(id, &givens) as f32))
}

/// The rock at the surface: the five kinds that cover most of this region, and the rest
/// together. They are counted once over the whole land, so no kind changes its tint.
pub(crate) fn rock(asked: &Asked) -> Laid {
    let land = &asked.sight.land;
    let mut cover: BTreeMap<RockId, i64> = BTreeMap::new();
    for (_, t) in land.in_use().filter(|(_, t)| !t.is_water()) { *cover.entry(t.rock).or_default() += t.area_m2; }
    let mut order: Vec<(RockId, i64)> = cover.into_iter().collect();
    order.sort_by_key(|(id, m2)| (std::cmp::Reverse(*m2), *id));
    let place = |rock: RockId| order.iter().position(|o| o.0 == rock).unwrap_or(5).min(5);
    let mut by_tract: Vec<Colour> = vec![colour::BARE; land.tracts.len()];
    for (id, t) in land.in_use().filter(|(_, t)| !t.is_water()) { by_tract[id.index()] = tint(place(t.rock), 0.85); }
    let mut laid = Laid::new(asked, vec![Layer::Ground { by_tract, soft_m: SOFT_TRACTS_M * 0.4 }]);
    laid.key.kinds = order.iter().take(5).enumerate().map(|(i, (id, _))| (Said::new(rock_word(asked, *id)), tint(i, 1.0))).collect();
    if order.len() > 5 { laid.key.kinds.push((Said::new("view.kind.other_rock"), tint(5, 1.0))); }
    laid
}

fn rock_word(asked: &Asked, rock: RockId) -> Word { Word::from(asked.sight.facts.rocks.get(rock).map_or_else(|| "view.kind.other_rock".to_string(), |r| format!("rock.{}", r.name))) }

pub(crate) fn says_rock(asked: &Asked, at: Spot) -> Option<Said> {
    let under = asked.sight.land.under(at).filter(|u| !matches!(u.wet, Wet::Sea | Wet::Lake(_)))?;
    Some(Said::new("view.says.rock").with(Arg::Phrase(rock_word(asked, under.rock))).with(Arg::Number(under.cover_m as f64, Unit::Metres)))
}

// ---------------------------------------------------------------- what a plot would cost

/// The plot everything is reckoned for: a hectare, a hundred metres each way.
const PLOT_M: f64 = 100.0;
/// Hours to fell, cart and grub up a cubic metre of standing timber, by hand. A guess of
/// mine from old books of forestry; what the wood fetches is not taken off.
const CLEAR_HOURS_M3: f64 = 6.0;

/// What it would take to buy, clear and level a hectare. The ground is bought for as many
/// years' rent as a safe loan of the same coin would bring in, cleared of its trees and cut
/// level, all of it at the wage of the town it belongs to.
///
/// `cost` has the exact sum, with powder and steam shovels, and a founder uses that one.
/// This is the same sum in its bare bones, near enough to colour a map by.
pub(crate) fn ground_cost(asked: &Asked, _: Day) -> Numbers {
    let (sight, all) = (asked.sight, &asked.sight.facts);
    let board = &sight.board;
    let hauls = all.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|t| all.ware(Ware::Hours(t.0)));
    let (loan, town_ground) = (all.ware(Ware::Loan(LoanKind::Safe)), all.ware(Ware::Ground(GroundKind::Town)));
    // A town asks its own market; where nobody was hired or lent to yet, the region's mean.
    let price = |ware: WareId| {
        let of = |t: TownId| (t.index() < board.wares.rows()).then(|| &board.wares[(t, ware)]).and_then(|l| l.went_for().or(l.slow)).map(|p| p.to_f64()).filter(|p| *p > 0.0);
        let each: Vec<Option<f64>> = board.towns.ids().map(of).collect();
        let known: Vec<f64> = each.iter().flatten().copied().collect();
        let mean = (!known.is_empty()).then(|| known.iter().sum::<f64>() / known.len() as f64);
        each.into_iter().map(move |p| p.or(mean)).collect::<Vec<_>>()
    };
    let wages = hauls.map(price).unwrap_or_else(|| vec![None; board.towns.len()]);
    let (rates, grounds) = (price(loan), price(town_ground));
    of_the_ground(asked, Unit::PoundsAHectare, Scale::Ratio, |id, t| {
        let line = board.tracts.get(id)?;
        let town = line.market?.index();
        let wage = (*wages.get(town)?)?;
        // Without any lending at all people still ask something for waiting.
        let rate = rates.get(town).copied().flatten().unwrap_or(0.05).max(0.005);
        let built = crate::ground::town_share(t) as f64;
        let farm = line.rent.at_least_none().to_f64().0;
        let rent = farm * (1.0 - built) + grounds.get(town).copied().flatten().map_or(farm, |g| g * PLOT_M * PLOT_M) * built;
        let timber = line.timber_m3.max(0.0) as f64 / (t.area_m2 as f64 / 1e4).max(1e-3);
        let dig = all.rocks.get(t.rock).map_or(1.0, |r| r.dig_hours_m3);
        // On an even slope half the plot is cut and the other half filled with it.
        let cut_m3 = PLOT_M * PLOT_M * PLOT_M * t.slope.max(0.0) as f64 / 8.0;
        Some((rent / rate + timber * CLEAR_HOURS_M3 * wage + cut_m3 * dig * wage) as f32)
    })
}

// ---------------------------------------------------------------- ore

/// The tint of each ore: the first five that the region found have one of their own and
/// keep it, the rest share the last. Of those that were known before the first day the ores
/// that a region stands or falls by go before clay and gravel, and what lies under much land
/// before what lies under little.
fn ore_places(asked: &Asked) -> Vec<OreId> {
    let sight = asked.sight;
    let mut first: BTreeMap<OreId, Day> = BTreeMap::new();
    for (bed, l) in sight.land.beds.iter().filter(|(_, l)| l.heap.is_none()) {
        let Some(found) = sight.board.lodes.get(bed).and_then(|l| l.found).filter(|d| *d <= asked.day) else { continue };
        let day = first.entry(l.bed.ore).or_insert(found);
        *day = (*day).min(found);
    }
    let wide = |ore: OreId| sight.land.beds.rows().iter().filter(|b| b.bed.ore == ore).map(|b| b.edge.area_m2()).sum::<f64>();
    let mut order: Vec<(Day, bool, f64, OreId)> = first.into_iter().map(|(o, d)| (d.max(Day::FIRST), !sight.facts.ores.get(o).is_some_and(|x| x.key_ground), wide(o), o)).collect();
    order.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.total_cmp(&a.2)).then(a.3.cmp(&b.3)));
    let mut order: Vec<OreId> = order.into_iter().map(|o| o.3).collect();
    if asked.chosen.unknown_too {
        // What nobody has found comes behind what is known, in the order of the facts.
        let mut rest: Vec<OreId> = sight.land.beds.rows().iter().filter(|b| b.heap.is_none()).map(|b| b.bed.ore).filter(|o| !order.contains(o)).collect();
        rest.sort_unstable();
        rest.dedup();
        order.extend(rest);
    }
    order
}

/// Is a bed of the ore that was asked for, if one was? What lies in heaps is on no map of the ground.
fn wanted(asked: &Asked, bed: &land::Lode) -> bool {
    bed.heap.is_none() && asked.good().is_none_or(|g| asked.sight.facts.ores.get(bed.bed.ore).is_some_and(|o| o.good == g))
}

/// Known ore hatched, closer where it is richer; a cross for a hole that found nothing. A
/// switch adds, fainter, what nobody has found.
pub(crate) fn deposits(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let order = ore_places(asked);
    // With one ore asked for there is one ink, and the tints are not needed.
    let one = asked.good().is_some();
    let place = |ore: OreId| if one { 5 } else { order.iter().position(|o| *o == ore).unwrap_or(5).min(5) };
    let found = |bed: BedId| sight.board.lodes.get(bed).and_then(|l| l.found).is_some_and(|d| d <= asked.day);
    // Clay and building stone lie under half of the land. They have a hatching that lets the
    // ores beside them be seen.
    let ink_of = |place: usize| if one || place < 5 { tint(place, 1.0) } else { [0.62, 0.58, 0.50, 1.0] };
    let mut there: Vec<OreId> = Vec::new();
    let mut hidden = false;
    let mut areas = Vec::new();
    for (id, b) in sight.land.beds.iter().filter(|(id, b)| known(asked, *id) && wanted(asked, b) && b.edge.0.len() >= 3) {
        let left: Amount = b.left.iter().copied().sum();
        if !left.is_some() { continue; }
        // How rich it is in the mean of what is left, between the leanest that anybody digs
        // and pure ore, by ratio: copper at two in a hundred is rich, iron at twenty lean.
        let clean: f64 = b.left.iter().map(|l| l.to_f64()).sum();
        let rock: f64 = b.left.iter().zip(b.bed.grade).map(|(l, g)| l.to_f64() / g.max(1e-6) as f64).sum();
        let grade = (clean / rock.max(1e-9)) as f32;
        let close = colour::share(grade, (0.002, 0.7), true).max(0.08);
        let c = ink_of(place(b.bed.ore));
        let much = if one || place(b.bed.ore) < 5 { 0.95 } else { 0.55 };
        let known = found(id);
        hidden |= !known;
        // Darker than the soft tint, because a hatching is mostly gaps; and washed out for
        // what is not known, since lines so thin cannot be seen through.
        let ink = if known { [c[0] * 0.72, c[1] * 0.72, c[2] * 0.72, much] } else { [0.45 + c[0] * 0.5, 0.45 + c[1] * 0.5, 0.45 + c[2] * 0.5, 0.6] };
        areas.push((b.edge.clone(), close, ink));
        if !there.contains(&b.bed.ore) { there.push(b.bed.ore); }
    }
    // Holes that found nothing stay on the map for the rest of a working life: whoever
    // would bore again looks at them.
    let since = asked.day - 40 * calendar::DAYS_IN_YEAR;
    let dry: Vec<(Ring, Colour)> = asked
        .record
        .happenings()
        .iter()
        .filter(|h| h.what == What::HoleDry && h.day <= asked.day && h.day > since)
        .filter_map(|h| Some((cross(h.at?, 9.0 * asked.metres_a_point), colour::charcoal(0.9))))
        .collect();
    if areas.is_empty() && dry.is_empty() { return Laid::nothing(asked); }
    let mut laid = Laid::new(asked, vec![Layer::Hatch { areas }]);
    laid.key.unit = Unit::Tonnes;
    there.sort_by_key(|o| (place(*o), *o));
    let own = there.iter().filter(|o| one || place(**o) < 5);
    laid.key.kinds = own.map(|o| (Said::new("view.kind.ore").with(Arg::Ore(*o)), ink_of(place(*o)))).collect();
    if !one && there.iter().any(|o| place(*o) == 5) { laid.key.kinds.push((Said::new("view.kind.other_ore"), ink_of(5))); }
    if hidden { laid.key.kinds.push((Said::new("view.kind.not_found"), [0.7, 0.7, 0.72, 1.0])); }
    if !dry.is_empty() {
        laid.key.kinds.push((Said::new("view.kind.dry_hole"), colour::charcoal(1.0)));
        laid.layers.push(Layer::Borders { rings: dry });
    }
    laid
}

/// Beds that are dug: as large as what is left in them, pale where it will soon be gone. Most of them last longer than anybody thinks ahead. These are small
/// rings, or the one mine that will close could not be told among a hundred dark discs.
pub(crate) fn what_is_left(asked: &Asked) -> Laid {
    let sight = asked.sight;
    let Some(shown) = shown(asked, asked.view()) else { return Laid::nothing(asked) };
    // By the pits, where there are any: the middle of its corners may lie far outside a bent bed, or beyond the region in the
    // sea. Of several works the one where most people dig.
    let mut pits: BTreeMap<BedId, (f32, WorksId)> = BTreeMap::new();
    for (id, w) in sight.board.works.iter().filter(|(_, w)| w.site.is_some() && w.state != WorksState::Gone) {
        let Some(bed) = w.lode else { continue };
        let most = pits.entry(bed).or_insert((-1.0, id));
        if w.hands > most.0 { *most = (w.hands, id); }
    }
    let spot = |id: BedId, edge: &Ring| {
        let middle = edge.middle();
        let pit = pits.get(&id).and_then(|p| lay::works_at(asked, p.1));
        // Else on the land that lies over it.
        pit.or_else(|| {
            let over = sight.land.tracts_in(edge).into_iter().map(|t| &sight.land.tracts[t]).filter(|t| !t.is_water() && edge.holds(t.middle));
            over.map(|t| t.middle).min_by(|a, b| a.far(middle).total_cmp(&b.far(middle)))
        }).unwrap_or(middle)
    };
    let rows: Vec<(BedId, Spot, f32, f32)> = shown
        .level
        .at
        .iter()
        .filter_map(|(at, years)| {
            let At::Bed(id) = at else { return None };
            let bed = sight.land.beds.get(*id).filter(|b| wanted(asked, b) && known(asked, *id))?;
            let tonnes = sight.board.lodes.get(*id)?.known_t as f32;
            Some((*id, spot(*id, &bed.edge), tonnes, *years))
        })
        .collect();
    if rows.is_empty() { return Laid::nothing(asked); }
    // From a single year to two centuries: beyond that nobody here will see the end of it.
    let ends = (1.0, 200.0);
    let lasts = |years: f32| years > ends.1;
    let shades = Shades::new(asked.view().hooks.inks, ends, true);
    let top = top_of(rows.iter().filter(|r| !lasts(r.3)).map(|r| r.2), 3);
    let ring = colour::charcoal(0.55);
    let discs = rows
        .iter()
        .map(|(id, at, tonnes, years)| {
            let (across, colour) = if lasts(*years) { (9.0, ring) } else { (across(*tonnes, top, LARGEST_DISC * 0.8).max(5.0), shades.mark(*years)) };
            Disc { at: *at, across, square: false, ring: lasts(*years), colour, of: Some(Thing::Bed(*id)) }
        })
        .collect();
    let mut key = key::bare(asked);
    if rows.iter().any(|r| !lasts(r.3)) {
        key::scale(&mut key, &shades, ends, true, Unit::Years);
        key.sizes = Unit::Tonnes;
        key.discs = key::sizes(top, |v| across(v, top, LARGEST_DISC * 0.8));
    }
    if rows.iter().any(|r| lasts(r.3)) { key.kinds.push((Said::new("view.kind.lasts").with(Arg::Number(ends.1 as f64, Unit::Years)), ring)); }
    Laid { layers: vec![Layer::Discs { discs }], key, towns: Vec::new() }
}

pub(crate) fn says_ore(asked: &Asked, at: Spot) -> Option<Said> {
    let here = asked.sight.land.beds.iter().filter(|(id, b)| known(asked, *id) && wanted(asked, b) && b.edge.holds(at));
    // Of several under one spot, the nearest to the surface.
    says_bed(asked, here.min_by(|a, b| a.1.bed.top_m.total_cmp(&b.1.bed.top_m).then(a.0.cmp(&b.0)))?.0, at)
}

/// Of the bed whose disc one points at. What lies elsewhere under the land nobody digs, and this view does not show it.
pub(crate) fn says_left(asked: &Asked, at: Spot) -> Option<Said> {
    let laid = what_is_left(asked);
    let disc = mark_at(asked, &laid.layers, at)?;
    if let Some(Thing::Bed(id)) = disc.of { says_bed(asked, id, disc.at) } else { None }
}

fn says_bed(asked: &Asked, id: BedId, at: Spot) -> Option<Said> {
    let sight = asked.sight;
    let b = sight.land.beds.get(id)?;
    let deep = sight.land.lode_top_m(id, at).unwrap_or(b.bed.top_m as f64);
    let line = sight.board.lodes.get(id);
    let found = line.and_then(|l| l.found).filter(|d| *d <= asked.day);
    let said = |word: &'static str| Said::new(word).with(Arg::Ore(b.bed.ore)).with(Arg::Number(deep, Unit::Metres));
    let Some(found) = found else { return Some(said("view.says.ore_hidden")) };
    let known_t = line.map_or(0.0, |l| l.known_t);
    Some(match line.and_then(|l| l.years_left) {
        Some(years) => said("view.says.ore_dug").with(Arg::Number(known_t, Unit::Tonnes)).with(Arg::Number(years as f64, Unit::Years)),
        None => said("view.says.ore").with(Arg::Number(known_t, Unit::Tonnes)).with(Arg::Year(found.year())),
    })
}
