//! What is decided about a tract is done to it here, and here this part hears what others
//! have done to the ground.
//!
//! The land's own book says who holds what. This part keeps its own dense copy of the
//! hectares it farms. A works or a street takes ground without asking the farmer's rows,
//! so the copy of each tract is held against the book once a month, a thirtieth of them
//! every day.

use crate::Fields;
use crate::digs;
use crate::choose::{self, Verdict};
use crate::given::*;
use crate::held::fields_of;
use crate::lay::Lay;
use crate::plot::*;
use crate::tools::PLOUGHING;
use crate::town::*;
use base::*;
use board::{Call, Look, Tray};
use land::{GroundAct, Tract, Use};
use rayon::prelude::*;

const M2: f64 = 10_000.0;

/// The next day on which somebody does something once in `every` days: the day that
/// [`Day::is_turn_of`] draws for this round or, if that is over, for the next.
pub(crate) fn next_turn(look: &Look, who: Key, every: i32, why: &str) -> i32 {
    let own = look.chance.who(who).why(why);
    let round = look.day.0.div_euclid(every);
    let of = |round: i32| round * every + own.nth(round as i64).below(every as u64) as i32;
    let this = of(round);
    if this > look.day.0 { this } else { of(round + 1) }
}

/// Every farmer whose day it is decides, all at once, and then it is done, in the order of
/// the tracts.
pub(crate) fn turns(f: &mut Fields, look: &Look, tray: &mut Tray) {
    let today = look.day.0;
    let who: Vec<usize> = f.due.iter().enumerate().filter(|(_, d)| **d <= today).map(|(i, _)| i).collect();
    crate::over_sea::look_up(f, look);
    // What stands ready of the ground that is being broken is a field from today on, before they think of the next.
    for i in &who { crate::breaks::turned(f, look, *i, tray); }
    let verdicts: Vec<Option<Verdict>> = {
        let f = &*f;
        who.par_iter().map(|i| choose::think(f, look, *i)).collect()
    };
    for (i, verdict) in who.into_iter().zip(verdicts) {
        f.due[i] = next_turn(look, f.farms[i].key, 365, "farm year");
        if let Some(v) = verdict { settle(f, look, v, tray); }
    }
}

fn settle(f: &mut Fields, look: &Look, v: Verdict, tray: &mut Tray) {
    let i = v.tract;
    let to = TownId(v.town as u32);
    if f.town_of[i] != to.0 {
        // Told today and carried out by everybody tomorrow, ourselves among them. Of a wood or
        // a moor as well: there may be a pit on it that has to follow its ground.
        let from = (f.town_of[i] != NOWHERE).then_some(TownId(f.town_of[i]));
        tray.call(choose::moved(i, from, to));
    }
    // Until the call is heard the ground is still held for the old town.
    let holds = if f.town_of[i] == NOWHERE { to } else { TownId(f.town_of[i]) };
    let grazed = crate::takes::beasts_on(look, f, i, holds, f.farms[i].own);
    // Hours and trees go by what was really turned: where corn still stands on a field nothing is planted yet.
    if let Some(kind) = v.rows { f.woods[i].plant = kind; }
    let mut hours = v.marl_hours;
    for (from, into, ha, each) in &v.turns {
        let ha = turn(f, look, i, *from, *into, *ha, holds, tray);
        hours += ha * each;
        if *into == PLANTED && v.rows.is_some() { f.woods[i].rows[0] += ha; }
    }
    crate::breaks::plan(f, i, &v.breaks, holds);

    // With ground that goes from the one side to the other go the beasts on it, and whoever has them is owed for them.
    let shifts = crate::takes::beasts_on(look, f, i, holds, v.own) - grazed;
    if let Some(t) = f.towns.get_mut(holds.index()) { t.small.turned += shifts; }
    let farm = &mut f.farms[i];
    farm.road = v.road;
    farm.plan = v.plan;
    farm.rent = v.rent;
    farm.parts = v.parts;
    farm.own = v.own;
    (farm.feeds, farm.feeds_worth) = (v.feeds, v.feeds_worth);
    (farm.took, farm.dear) = (v.took, v.dear);
    if v.marl > 0.0 {
        let s = &mut f.soils[i];
        s.sweet += (1.0 - s.sweet) * v.marl;
    }
    (f.woods[i].keeper, f.woods[i].fells) = (v.keeper, v.fells);
    if v.kept > 0.05 { keep_wood(f, look, i, v.kept, tray); }
    crate::held::stumps(f, look, i);
    if let Some(t) = f.towns.get_mut(holds.index()) {
        // Whoever works a field digs the marl for it, and lays it down to grass.
        t.small.falls_to(hours * v.own);
        let hours = hours * (1.0 - v.own);
        let all = t.backlog + hours;
        if all > 0.0 { t.cleared_at = (t.cleared_at * t.backlog + t.wage * hours) / all; }
        t.backlog = all;
    }
    let rears = f.towns.get(holds.index()).map_or(&[][..], |t| &t.rears);
    herds(&mut f.lives[i], &v.herds, &f.lay, rears, v.pays);
    standing(f, i, [v.hay, v.trees, v.coppice]);
    // What he said last year is over.
    f.thirst.remove(&(i as u32));
    if let Some(t) = v.thirsts { f.thirst.insert(i as u32, t); }
    if let Some(plan) = v.build {
        f.farms[i].digging = true;
        if v.takes_water > 0.0 {
            let river = digs::river_of(f, look, i);
            digs::draw(&mut f.drawn, look, river, v.takes_water);
        }
        tray.call(Call::Build(plan));
    }
}

/// Puts one turn of the ground on the tray and into our own copy. Tells how many hectares it came to.
#[allow(clippy::too_many_arguments)]
pub(crate) fn turn(f: &mut Fields, look: &Look, i: usize, from: usize, to: usize, ha: f32, town: TownId, tray: &mut Tray) -> f32 {
    // What stands is reaped first: only ploughland that bears nothing now goes to another
    // use. The rest waits for a year in which the farmer's day falls after its harvest.
    let ha = if from == PLOUGH {
        let taken: f32 = f.slots[i][..FIELDS_KEPT].iter().map(Slot::takes).sum();
        ha.min((f.ground[i][PLOUGH] - taken).max(0.0))
    } else { ha };
    if ha <= 0.0 { return 0.0; }
    let tract = TractId(i as u32);
    let who = Party::Farms(town);
    let holder = |cover: usize| if cover == WILD { Party::Nobody } else { who };
    let mut m2 = (ha as f64 * M2 + 0.5) as i64;
    let Some(t) = look.land.tracts.get(tract) else { return 0.0 };
    let tag = TAG_TRACT + tract.0;
    if from == WILD {
        // Nobody's ground is wild, or was used once and left. Both are free.
        for what in [Use::Wild, Use::Idle] {
            let there: i64 = t.held.iter().filter(|h| h.what == what && h.holder == Party::Nobody).map(|h| h.m2).sum();
            let n = m2.min(there);
            if n <= 0 { continue; }
            tray.ground(who, tag, GroundAct::Turn { tract, from: (what, Party::Nobody), to: (USES[to], holder(to)), m2: n });
            m2 -= n;
        }
    } else {
        // Held for this town, or still for the one it sold in before.
        for h in t.held.iter().filter(|h| h.what == USES[from] && matches!(h.holder, Party::Farms(_))) {
            let n = m2.min(h.m2);
            if n <= 0 { break; }
            tray.ground(who, tag, GroundAct::Turn { tract, from: (h.what, h.holder), to: (USES[to], holder(to)), m2: n });
            m2 -= n;
        }
    }
    let g = &mut f.ground[i];
    let ha = ha.min(g[from]);
    g[from] -= ha;
    g[to] += ha;
    if from == PLANTED {
        // The rows that stood there are felled with it.
        let left = 1.0 - (ha / (g[PLANTED] + ha).max(1e-3)).clamp(0.0, 1.0);
        for r in &mut f.woods[i].rows { *r *= left; }
    }
    ha
}

/// The state takes a wood that was nobody's into keeping.
fn keep_wood(f: &mut Fields, look: &Look, i: usize, ha: f32, tray: &mut Tray) {
    let tract = TractId(i as u32);
    let Some(t) = look.land.tracts.get(tract) else { return };
    let there: i64 = t.held.iter().filter(|h| h.what == Use::Wild && h.holder == Party::Nobody).map(|h| h.m2).sum();
    let m2 = ((ha as f64 * M2) as i64).min(there);
    if m2 <= 0 { return; }
    tray.ground(Party::State, TAG_TRACT + tract.0, GroundAct::Turn { tract, from: (Use::Wild, Party::Nobody), to: (Use::Wood, Party::State), m2 });
    let ha = (m2 as f64 / M2) as f32;
    f.ground[i][WILD] -= ha;
    f.ground[i][WOOD] += ha;
    if let Some(t) = f.towns.get_mut(f.town_of[i] as usize) { (t.kept_ha, t.forest_ha) = (t.kept_ha + ha, t.forest_ha + ha); }
}

/// Fells hectares of natural wood for fields. The timber goes to the town's barn, or home with the families who felled it: it is the
/// one good thing about clearing.
pub(crate) fn clear(f: &mut Fields, i: usize, ha: f32, town: TownId, theirs: bool) {
    let w = &mut f.woods[i];
    let stand: f32 = w.ages.iter().sum();
    if stand <= 0.0 { return; }
    let share = (ha / stand).min(1.0);
    let whole = f.lay.kinds.get(w.kind as usize).copied().flatten().map_or(0.0, |k| k.0);
    let m3: f32 = w.ages.iter().zip(GROWN).map(|(a, s)| a * s).sum::<f32>() * share * whole;
    for a in &mut w.ages { *a *= 1.0 - share; }
    // Only stems thick enough to be worth the cart. The rest is burnt where it lies, as
    // settlers did.
    let worth = f.farms[i].road.tonne as f64 * 0.7;
    if let (Some(k), Some(t)) = (f.lay.ids.timber, f.towns.get_mut(town.index())) {
        if t.price(k) > worth { if theirs { t.small.barn[0][k as usize] += m3 * 0.6; } else { t.gate[k as usize] += m3 * 0.6; } }
    }
}

/// The herds a farmer wants. A new kind needs a place that is free.
///
/// Nobody drives his sheep to the butcher because cows would pay better, and then looks at an empty
/// pasture until a cow is for sale. The old ones go as the new ones come: of a kind that he would
/// rather not have he keeps as many as the grass feeds that the others do not eat yet, and breeds more
/// of them as long as they pay (`pays`, a bit for each kind). It was once a fifth fewer each year, and
/// since what pays best is another beast in every second year, and nobody had those for sale, half of
/// the grass of a country stood empty. Only where a better kind waits for a place does the
/// smallest of the others make room for it.
fn herds(live: &mut Live, wants: &[(u16, f32); BEASTS_KEPT], lay: &Lay, rears: &[f32], pays: u32) {
    let eats = |kind: u16| { let k = &lay.herds[kind as usize]; k.eats_with(rears.get(kind as usize).copied().unwrap_or(k.reared)) * k.grass };
    for h in &mut live.herds { h.want = 0.0; }
    let (mut meant, mut there) = (0.0f32, 0.0f32);
    for (kind, heads) in wants.iter().filter(|w| w.0 != NONE && w.1 > 0.05) {
        let shed = lay.herds[*kind as usize].shed;
        if !shed { meant += heads * eats(*kind); }
        let at = live.herds.iter().position(|h| h.kind == *kind).or_else(|| live.herds.iter().position(|h| h.kind == NONE));
        // Otherwise it waits until the last of the old kind has gone.
        let Some(at) = at else { continue };
        let h = &mut live.herds[at];
        h.kind = *kind;
        if !shed { there += h.heads.min(*heads) * eats(*kind); }
        // Half of the way in a year at the most: the byre has to be built and the flock bred.
        h.want = if h.heads <= 0.0 { heads * 0.4 } else { h.heads + (heads - h.heads) * 0.6 };
    }
    let mut left = (meant - there).max(0.0);
    let waits = wants.iter().any(|w| w.0 != NONE && w.1 > 0.05 && !live.herds.iter().any(|h| h.kind == w.0));
    let other = |h: &Beasts| h.kind != NONE && h.want <= 0.0 && !lay.herds[h.kind as usize].shed;
    let least = (0..BEASTS_KEPT).filter(|n| waits && other(&live.herds[*n])).min_by(|a, b| { let of = |n: usize| live.herds[n].heads * eats(live.herds[n].kind); of(*a).total_cmp(&of(*b)) });
    for (n, h) in live.herds.iter_mut().enumerate().filter(|(_, h)| other(h)) {
        let fills = left / eats(h.kind).max(1e-3);
        h.want = if least == Some(n) || pays & (1 << h.kind) == 0 { fills.min(h.heads * 0.8) } else if fills > h.heads { h.heads + (fills - h.heads) * 0.6 } else { fills };
        if h.want < 0.5 { h.want = 0.0; }
        left = (left - h.want * eats(h.kind)).max(0.0);
    }
}

/// Whoever comes by sea to stay brings a few beasts to breed from, of kinds that farmers here want and nobody has: to the farm that wants most of them, before all others round the town
/// where the ship lands. A farmer buys his first cow of a neighbour, and of what there is none in the whole country he could wait for ever: on new land the seven horses that had been landed were gone after nine years,
/// and in 1918 there was still neither a horse nor a sheep nor a hen, though the first farm of the list had meant to keep a hundred and seventy sheep since it was broken.
pub(crate) fn by_ship(f: &mut Fields, look: &Look, town: TownId, people: u32) {
    /// So few grown ones in the whole country are as good as none.
    const NONE_THERE: f64 = 20.0;
    let mut there = vec![0.0f64; f.lay.herds.len()];
    for b in f.lives.iter().flat_map(|l| &l.herds).filter(|b| b.kind != NONE) { there[b.kind as usize] += b.heads as f64; }
    let tonnes = people as f64 * look.given(&LANDS_WITH);
    for kind in (0..there.len()).filter(|k| there[*k] < NONE_THERE) {
        let wants = |i: usize| f.lives[i].herds.iter().find(|b| b.kind as usize == kind).map_or(0.0, |b| b.want - b.heads);
        let best = (0..f.lives.len()).filter(|i| wants(*i) > 0.5).max_by(|a, b| {
            let near = |i: usize| f.town_of.get(i).is_some_and(|t| *t as usize == town.index());
            near(*a).cmp(&near(*b)).then(wants(*a).total_cmp(&wants(*b))).then(b.cmp(a))
        });
        let Some(i) = best else { continue };
        let n = (tonnes / f.lay.herds[kind].weight.max(1e-3) as f64) as f32;
        if let Some(b) = f.lives[i].herds.iter_mut().find(|b| b.kind as usize == kind) { b.heads += n; }
    }
}

/// What stands for years: hay, trees that bear, coppice, and which of each is wanted where there is none yet.
pub(crate) fn standing(f: &mut Fields, i: usize, [hay, trees, coppice]: [Option<u16>; 3]) {
    let g = f.ground[i];
    let rows: f32 = f.woods[i].rows.iter().sum();
    let wants = [(HAY, hay, g[MEADOW]), (TREES, trees, g[ORCHARD]), (COPPICE, coppice, (g[PLANTED] - rows).max(0.0))];
    for (slot, crop, ha) in wants {
        let s = &mut f.slots[i][slot];
        if ha <= 0.05 {
            *s = Slot::default();
            continue;
        }
        let kept = if s.is_free() { crop } else { Some(s.crop) };
        // An orchard is grubbed up for another kind only when it bears nothing yet, or when
        // the ground is given up. Hay is hay.
        let Some(c) = kept.or(crop) else { continue };
        let (_, [sow, reap]) = f.lay.crop_at(i, c as usize);
        if s.is_free() {
            let bears = if slot == TREES { 0.0 } else { 1.0 };
            *s = Slot { crop: c, stage: Stage::Growing, sow, reap, ha, stands: ha, bears, ..Slot::default() };
        } else if ha > s.ha {
            if slot == TREES { s.bears *= s.ha / ha; }
            s.ha = ha;
            s.stands = if s.stage == Stage::Ripe { s.stands } else { ha };
        } else {
            let left = ha / s.ha.max(0.01);
            (s.ha, s.stands, s.todo) = (ha, s.stands * left, s.todo * left);
        }
    }
}

// ---------------------------------------------------------------- the week on the fields

/// Once a week each tract sees to its fields: crops of the plan that have no place yet get
/// one, those that are given up lose theirs after the harvest.
pub(crate) fn fields_round(f: &mut Fields, look: &Look) {
    let Fields { farms, ground, slots, lay, .. } = f;
    let (farms, ground, lay) = (&*farms, &*ground, &*lay);
    let weekday = look.day.of_week() as usize;
    slots.par_iter_mut().enumerate().skip(weekday).step_by(7).for_each(|(i, slots)| {
        let ha = ground[i][PLOUGH];
        if ha <= 0.0 && slots[..FIELDS_KEPT].iter().all(Slot::is_free) { return; }
        let plan = &farms[i].plan;
        let parts = [1.0 - farms[i].own, farms[i].own];
        // Ground that was opened for a crop which gets less of it now is open for whatever comes there.
        let mut open = [0.0f32; 2];
        for s in slots[..FIELDS_KEPT].iter_mut().filter(|s| !s.is_free()) {
            let share = plan.iter().find(|p| p.0 == s.crop).map_or(0.0, |p| p.1);
            if s.stage == Stage::Bare {
                s.ha = share * ha;
                for n in 0..2 {
                    let over = (s.opened[n] - s.ha * parts[n]).max(0.0);
                    s.opened[n] -= over;
                    open[n] += over;
                }
                if share <= 0.0 { *s = Slot::default(); }
            }
        }
        for (crop, share) in plan.iter().filter(|p| p.0 != NONE && p.1 > 0.0) {
            if slots[..FIELDS_KEPT].iter().any(|s| s.crop == *crop) { continue; }
            let Some(s) = slots[..FIELDS_KEPT].iter_mut().find(|s| s.is_free()) else { continue };
            let (_, [sow, reap]) = lay.crop_at(i, *crop as usize);
            *s = Slot { crop: *crop, sow, reap, ha: share * ha, ..Slot::default() };
        }
        if open[0] + open[1] <= 0.0 { return; }
        for s in slots[..FIELDS_KEPT].iter_mut().filter(|s| !s.is_free() && s.stage == Stage::Bare && lay.crops[s.crop as usize].hours[PLOUGHING] > 0.0) {
            for n in 0..2 {
                let takes = open[n].min((s.ha * parts[n] - s.opened[n]).max(0.0));
                s.opened[n] += takes;
                open[n] -= takes;
            }
        }
    });
}

// ---------------------------------------------------------------- held against the book

/// What the land's book says the farms and the wild have of a tract.
fn of_book(t: &Tract) -> Ground {
    let mut g = [0i64; COVERS];
    for h in &t.held {
        let cover = match (h.what, h.holder) {
            (Use::Wild | Use::Idle, Party::Nobody) => WILD,
            // The state's forests are tended by the same hands.
            (Use::Wood | Use::Planted, Party::State) | (_, Party::Farms(_)) => match USES.iter().position(|u| *u == h.what) {
                Some(WILD) | None => continue,
                Some(k) => k,
            },
            _ => continue,
        };
        g[cover] += h.m2;
    }
    g.map(|m2| (m2 as f64 / M2) as f32)
}

/// Brings one tract's rows in line with the book. What stood on ground that somebody took
/// is gone with it, and so is what was dug there.
fn hold_against(f: &mut Fields, look: &Look, i: usize) {
    let before = f.ground[i];
    in_line(f, look, i);
    let left = left_of(&before, &f.ground[i]);
    if left < 1.0 { digs::built_over(f, look, i, left); }
}

/// Which part of the farmed ground is left when others have taken some of a tract. What only is wild again, since a turning was refused or stands in the book tomorrow, nobody has taken.
fn left_of(before: &Ground, now: &Ground) -> f32 {
    let farms = farmed(before);
    let gone = (farms - farmed(now)).min(before.iter().sum::<f32>() - now.iter().sum::<f32>());
    if gone > 0.01 { 1.0 - gone / farms } else { 1.0 }
}

fn in_line(f: &mut Fields, look: &Look, i: usize) {
    let Some(t) = look.land.tracts.get(TractId(i as u32)) else { return };
    if f.farms[i].gone { return; }
    let (old, new) = (f.ground[i], of_book(t));
    f.ground[i] = new;
    let less = |k: usize| if old[k] > new[k] + 0.01 { (new[k] / old[k].max(0.01)).clamp(0.0, 1.0) } else { 1.0 };
    let shrink = |s: &mut Slot, by: f32| {
        if by >= 1.0 || s.is_free() { return; }
        s.ha *= by;
        s.todo *= by;
        s.stands *= by;
    };
    let slots = &mut f.slots[i];
    for s in slots[..FIELDS_KEPT].iter_mut() { shrink(s, less(PLOUGH)); }
    shrink(&mut slots[HAY], less(MEADOW));
    shrink(&mut slots[TREES], less(ORCHARD));
    shrink(&mut slots[COPPICE], less(PLANTED));
    let w = &mut f.woods[i];
    for r in &mut w.rows { *r *= less(PLANTED); }
    let room = (new[WILD] + new[IDLE] + new[WOOD]).max(0.0);
    let stand: f32 = w.ages.iter().sum();
    if stand > room { for a in &mut w.ages { *a *= room / stand.max(1e-6); } }
}

/// A thirtieth of all tracts each day, and those whose turning was refused.
pub(crate) fn look_again(f: &mut Fields, look: &Look, tray: &mut Tray) {
    for i in std::mem::take(&mut f.again) { hold_against(f, look, i as usize); }
    let from = look.day.0.rem_euclid(30) as usize;
    for i in (from..f.farms.len()).step_by(30) {
        if drowned(f, look, i) { continue; }
        hold_against(f, look, i);
        // Ground that is still written down for another town's farms is put right.
        let town = f.town_of[i];
        let tract = TractId(i as u32);
        let Some(t) = look.land.tracts.get(tract).filter(|t| town != NOWHERE && t.into.is_empty()) else { continue };
        for h in t.held.iter().filter(|h| matches!(h.holder, Party::Farms(x) if x.0 != town)) {
            let to = Party::Farms(TownId(town));
            tray.ground(to, TAG_TRACT + tract.0, GroundAct::Turn { tract, from: (h.what, h.holder), to: (h.what, to), m2: h.m2 });
        }
    }
}

/// Has a reservoir filled this tract, and is no field left above the water? Then it is a lake from now on: nothing
/// grows on it, and in some years there are fish. Water that has lost a corner to a quay is
/// still water, so it is never asked the other way round.
fn drowned(f: &mut Fields, look: &Look, i: usize) -> bool {
    if f.water[i] || f.farms[i].gone || !look.land.tracts.get(TractId(i as u32)).is_some_and(|t| t.is_water() && t.farmed_m2() == 0) { return false; }
    f.water[i] = true;
    // Nobody leads water to fields that lie under it, nor asks for a dam to have more.
    digs::built_over(f, look, i, 0.0);
    f.farms[i].digging = false;
    f.thirst.remove(&(i as u32));
    f.breaks.remove(&(i as u32));
    f.lay.drown(look, i);
    f.ground[i] = [0.0; COVERS];
    f.slots[i] = [Slot::default(); SLOTS];
    f.lives[i] = Live::default();
    f.woods[i] = Woods::default();
    f.town_of[i] = NOWHERE;
    f.due[i] = i32::MAX;
    true
}

// ---------------------------------------------------------------- hearing

/// A tract was cut into others. Each gets its part of everything by area.
pub(crate) fn split(f: &mut Fields, look: &Look, tract: TractId, into: &[TractId]) {
    let i = tract.index();
    if i >= f.farms.len() || f.farms[i].gone { return; }
    let whole: f64 = into.iter().filter_map(|c| look.land.tracts.get(*c)).map(|t| t.area_m2 as f64).sum::<f64>().max(1.0);
    // Ditches lie on what is farmed. A tract is cut because one end of it is built over: that end has none of them.
    let books: Vec<Ground> = into.iter().map(|c| look.land.tracts.get(*c).map_or([0.0; COVERS], of_book)).collect();
    let now: Ground = std::array::from_fn(|u| books.iter().map(|g| g[u]).sum());
    let (all, left) = (farmed(&now), left_of(&f.ground[i], &now));
    if left < 1.0 { digs::built_over(f, look, i, left); }
    let mut parts: Vec<(usize, f32)> = Vec::new();
    // Whoever digs there goes on in the largest of them (`building`, `Call::Split`), and it is that one that waits for him.
    let dug = into.iter().copied().max_by_key(|t| look.land.tracts.get(*t).map_or(0, |t| t.area_m2));
    for (c, book) in into.iter().zip(&books) {
        let k = c.index();
        let Some(t) = look.land.tracts.get(*c).filter(|_| k < f.farms.len()) else { continue };
        let part = (t.area_m2 as f64 / whole) as f32;
        f.town_of[k] = f.town_of[i];
        f.ground[k] = f.ground[i].map(|ha| ha * part);
        f.soils[k] = f.soils[i];
        f.slots[k] = f.slots[i].map(|s| Slot { ha: s.ha * part, todo: s.todo * part, stands: s.stands * part, opened: s.opened.map(|ha| ha * part), ..s });
        let mut live = f.lives[i];
        for h in &mut live.herds { (h.heads, h.want, h.bred) = (h.heads * part, h.want * part, h.bred.map(|n| n * part)); }
        live.fish *= part;
        live.guests *= part;
        f.lives[k] = live;
        let mut woods = f.woods[i];
        for a in woods.ages.iter_mut().chain(&mut woods.rows) { *a *= part; }
        f.woods[k] = woods;
        parts.push((k, part));
        let old = f.farms[i].clone();
        let ditches = if all > 0.0 { farmed(book) / all } else { part };
        f.farms[k] = Farm {
            key: t.key,
            gone: false,
            area_ha: (t.area_m2 as f64 / M2) as f32,
            drained: old.drained * ditches,
            watered: old.watered * ditches,
            stepped: old.stepped * ditches,
            piped: old.piped * ditches,
            pumped: old.pumped * ditches,
            stumps: old.stumps * part,
            digging: old.digging && dug == Some(*c),
            feeds: old.feeds.map(|x| x * part),
            ..old
        };
        if let Some(river) = f.led.get(&(i as u32)).copied() { f.led.insert(k as u32, river); }
        f.due[k] = next_turn(look, t.key, 365, "farm year");
        // The halves were unlike, so the book may have each of them otherwise.
        in_line(f, look, k);
    }
    crate::breaks::split(f, i, &parts);
    f.farms[i].gone = true;
    f.ground[i] = [0.0; COVERS];
    f.slots[i] = [Slot::default(); SLOTS];
    f.lives[i] = Live::default();
    f.woods[i] = Woods::default();
    f.town_of[i] = NOWHERE;
    f.due[i] = i32::MAX;
}

/// By town: the part of its farms' coin and stores that has gone along with land this evening. The books still show all of it until tomorrow.
pub(crate) type Gone = std::collections::BTreeMap<u32, f64>;

/// A tract sells in another town now, by our own choice or because a town began or ended.
/// Its ground changes hands, and its share of the old farms' coin and stores goes along.
pub(crate) fn district(f: &mut Fields, look: &Look, tract: TractId, to: TownId, gone: &mut Gone, tray: &mut Tray) {
    let i = tract.index();
    if i >= f.farms.len() || !f.towns.get(to.index()).is_some_and(|t| t.alive) { return; }
    if f.farms[i].gone {
        // Cut in two since somebody spoke of it: each piece goes there.
        for child in heirs(look, tract).into_iter().filter(|c| *c != i) { district(f, look, TractId(child as u32), to, gone, tray); }
        return;
    }
    let was = f.town_of[i];
    if was == to.0 { return; }
    f.town_of[i] = to.0;
    f.farms[i].sells_since = look.day;
    f.farms[i].road = choose::road_to(f, look, i, to);
    if let Some(t) = look.land.tracts.get(tract) {
        for h in &t.held {
            let Party::Farms(from) = h.holder else { continue };
            if from == to { continue; }
            tray.ground(Party::Farms(to), TAG_TRACT + tract.0, GroundAct::Turn { tract, from: (h.what, h.holder), to: (h.what, Party::Farms(to)), m2: h.m2 });
        }
    }
    let here = farmed(&f.ground[i]);
    // The farms of a town that is no more shared out what they had on its last day.
    if here <= 0.05 || !f.towns.get(was as usize).is_some_and(|t| t.alive && t.farmed_ha > 0.05) { return; }
    let mut old = std::mem::take(&mut f.towns[was as usize]);
    let new = &mut f.towns[to.index()];
    // Out here the families may have little of the ground and the great farm most of it, or the
    // other way round. Each side gives by its own fields.
    let theirs = f.farms[i].own * fields_of(&f.ground[i]);
    let small = if old.small.ha > 0.05 { (theirs / old.small.ha).min(1.0) } else { 0.0 };
    let (great, all) = (here - theirs, old.farmed_ha - old.small.ha);
    let share = if all > 0.05 { (great / all).clamp(0.0, 1.0) } else { (here / old.farmed_ha).min(1.0) };
    if new.purse.is_some() {
        pass_on(look, TownId(was), &old, new, share as f64, gone, tray);
    } else {
        // A town founded today has no purse before tomorrow. It is sent after them then.
        match new.follows.iter_mut().find(|x| x.0 == was) {
            // Each time so large a part of what is left.
            Some(x) => x.1 = 1.0 - (1.0 - x.1) * (1.0 - share),
            None => new.follows.push((was, share)),
        }
    }
    hand_over(&mut old, new, [share, small], here, look.day);
    f.towns[was as usize] = old;
}

/// What is no entry in the books yet goes along too: ricks, what waits at the farm gates and
/// in the pens, barns, and how much of the ground belongs to landlords.
pub(crate) fn hand_over(old: &mut TownFarm, new: &mut TownFarm, [share, small]: [f32; 2], ha: f32, today: Day) {
    let lists = [(&mut old.ricks, &mut new.ricks), (&mut old.gate, &mut new.gate), (&mut old.pens, &mut new.pens)];
    for (from, to) in lists {
        for (a, b) in from.iter_mut().zip(to.iter_mut()) {
            let n = *a * share;
            *a -= n;
            *b += n;
        }
    }
    for y in &mut old.yokes {
        let goes = crate::breed::Yoke { learns: y.learns * share, wants: 0.0, ..*y };
        y.learns -= goes.learns;
        match new.yokes.iter_mut().find(|x| (x.from, x.into) == (y.from, y.into)) { Some(x) => x.learns += goes.learns, None => new.yokes.push(goes) }
    }
    crate::held::hand_over(&mut old.small, &mut new.small, small, today);
    // Hedges that wait for hands, and what the year has brought so far beside what it brings usually.
    if new.backlog + old.backlog * share > 0.0 { new.cleared_at = (new.cleared_at * new.backlog + old.cleared_at * old.backlog * share) / (new.backlog + old.backlog * share); }
    for (from, to) in [(&mut old.backlog, &mut new.backlog), (&mut old.slops, &mut new.slops)].into_iter().chain(old.harvest.iter_mut().zip(&mut new.harvest)) {
        let n = *from * share;
        (*from, *to) = (*from - n, *to + n);
    }
    let barns = old.barns * share;
    old.barns -= barns;
    new.barns += barns;
    let whole = new.farmed_ha + ha;
    if whole > 0.0 { new.let_share += (old.let_share - new.let_share) * ha / whole; }
    new.farmed_ha = whole;
    old.farmed_ha = (old.farmed_ha - ha).max(0.0);
}

/// Hands a share of what is left of one town's farm purse and barn to another's. A village comes tract by tract, and what those before it take along lies there until tomorrow: when each had
/// its share of the whole purse, half of the land took two thirds of the coin.
pub(crate) fn pass_on(look: &Look, was: TownId, old: &TownFarm, new: &TownFarm, share: f64, gone: &mut Gone, tray: &mut Tray) {
    use books::{BookAct, Why};
    let gone = gone.entry(was.0).or_insert(0.0);
    let share = share * (1.0 - *gone);
    *gone += share;
    let who = Party::Farms(was);
    if let (Some(a), Some(b)) = (old.purse, new.purse) {
        let coin = look.books.can_pay(a).share(share);
        if coin.is_some() { tray.book(who, TAG_PAY, BookAct::Pay { from: a, to: b, most: coin, why: Why::Moved }); }
    }
    if let (Some(a), Some(b)) = (old.store, new.store) {
        for (good, there) in &look.books.store(a).goods {
            let n = there.share(share);
            if n.is_some() { tray.book(who, TAG_PAY, BookAct::Move { from: a, to: b, good: *good, most: n, why: Why::Moved }); }
        }
    }
}

/// Something the farms had asked for stands.
pub(crate) fn built(f: &mut Fields, look: &Look, town: TownId, what: &board::ProjectWhat) {
    use board::ProjectWhat::*;
    match what {
        // A wall along the river is asked for in the farms' name, and `building` keeps it (`Board::walls`): nobody has drained a field by it.
        Ground { build, .. } if !crate::could_build(look.facts, *build) => {}
        Ground { build, tract, m2 } => {
            let ids = f.lay.ids;
            // It may have been cut in two while they were digging.
            for i in heirs(look, *tract) {
                let ha = (*m2 as f64 / M2) as f32;
                let part = look.land.tracts[TractId(i as u32)].area_m2 as f32 / look.land.tracts[*tract].area_m2.max(1) as f32;
                let ha = ha * part.min(1.0);
                let source = if Some(*build) == ids.main_ditch { digs::source(f, look, i) } else { None };
                let river = digs::river_of(f, look, i);
                let farm = &mut f.farms[i];
                farm.digging = false;
                if Some(*build) == ids.terrace {
                    farm.stepped += ha;
                } else if Some(*build) == ids.main_ditch {
                    // The water stands at the edge of the field. Now it has to be led over it.
                    if let Some((river, _)) = source { f.led.insert(i as u32, river); }
                } else if Some(*build) == ids.ditch && ids.open_ditch.is_some() {
                    farm.watered += ha;
                    if let Some(river) = river { f.led.entry(i as u32).or_insert(river); }
                } else {
                    farm.drained += ha;
                    if Some(*build) == ids.drains { farm.piped += ha; }
                    if Some(*build) == ids.pumps { farm.pumped += ha; }
                }
                // The next look at this ground need not wait a year.
                f.due[i] = f.due[i].min(look.day.0 + 1 + (f.farms[i].key.0 % 30) as i32);
            }
        }
        Plant { build, size, recipes, .. } => {
            let lay = &f.lay;
            let Some(tf) = f.towns.get_mut(town.index()) else { return };
            if Some(*build) == lay.ids.farmyard {
                tf.barns += size;
                tf.barns_rising = false;
            } else {
                crate::yards::stands(lay, tf, *build, *size, recipes);
            }
        }
        _ => {}
    }
}

pub(crate) fn given_up(f: &mut Fields, look: &Look, town: TownId, what: &board::ProjectWhat) {
    use board::ProjectWhat::*;
    match what {
        Ground { build, .. } if !crate::could_build(look.facts, *build) => {}
        Ground { tract, build, m2 } => {
            for i in heirs(look, *tract) { f.farms[i].digging = false; }
            // The river keeps the water that was meant for it.
            if Some(*build) == f.lay.ids.ditch {
                let river = digs::river_of(f, look, tract.index());
                digs::draw(&mut f.drawn, look, river, -(*m2 as f64 / M2 * look.given(&WATER_L_S_HA) / 1000.0) as f32);
            }
        }
        Plant { build, recipes, .. } => {
            let lay = &f.lay;
            let Some(tf) = f.towns.get_mut(town.index()) else { return };
            if Some(*build) == lay.ids.farmyard { tf.barns_rising = false; } else { crate::yards::stands(lay, tf, *build, 0.0, recipes); }
        }
        _ => {}
    }
}

/// The tracts in use that came of one.
fn heirs(look: &Look, tract: TractId) -> Vec<usize> {
    let mut out = Vec::new();
    let mut open = vec![tract];
    while let Some(t) = open.pop() {
        let Some(x) = look.land.tracts.get(t) else { continue };
        if x.into.is_empty() { out.push(t.index()); } else { open.extend(x.into.iter().copied()); }
    }
    out.sort_unstable();
    out
}

/// One empty row for a tract that is new.
pub(crate) fn new_rows(f: &mut Fields, look: &Look) {
    let lay: &Lay = &f.lay;
    let district = look.given(&FIRST_FOOD);
    for (id, t) in look.land.tracts.iter().skip(f.farms.len()) {
        let p = &lay.place[id.index()];
        let gone = !t.into.is_empty();
        f.farms.push(Farm {
            key: t.key,
            gone,
            area_ha: (t.area_m2 as f64 / M2) as f32,
            plan: [(NONE, 0.0); FIELDS_KEPT],
            ..Farm::default()
        });
        f.town_of.push(NOWHERE);
        f.water.push(p.water);
        f.due.push(if gone || p.water { i32::MAX } else { next_turn(look, t.key, 365, "farm year") });
        let ground = if p.water { [0.0; COVERS] } else { of_book(t) };
        f.ground.push(ground);
        // Wild ground is as full of food as it gets: what comes in and what is lost are even.
        let good = 0.35 + 1.1 * p.good as f64;
        let pool = |back: &Given, lost: &Given| (look.given(back) * good / look.given(lost) * district) as f32;
        f.soils.push(Soil { food: [pool(&BACK_N, &LOST_N), pool(&BACK_P, &LOST_P), pool(&BACK_K, &LOST_K)], mould: 0.0, foul: 0.0, stirred: 1.0, sweet: if p.limy { 1.0 } else { 0.6 } });
        f.slots.push([Slot::default(); SLOTS]);
        f.lives.push(Live { turf: 0.9, wild: 1.0, fish: p.fish * 0.8, ..Live::default() });
        // A wild wood has trees of every age, and most of them old.
        let stand = ground[WILD] * p.trees;
        f.woods.push(Woods { kind: p.kind, ages: [0.06, 0.09, 0.12, 0.15, 0.58].map(|a| a * stand), ..Woods::default() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half of the fields under a street take half of the ditches along. A pasture that the book does not have yet, or has refused, takes none.
    #[test]
    fn what_others_took() {
        let of = |wild: f32, plough: f32, pasture: f32| { let mut g = [0.0; COVERS]; (g[WILD], g[PLOUGH], g[PASTURE]) = (wild, plough, pasture); g };
        assert_eq!(left_of(&of(10.0, 40.0, 0.0), &of(10.0, 20.0, 0.0)), 0.5);
        assert_eq!(left_of(&of(10.0, 40.0, 40.0), &of(50.0, 40.0, 0.0)), 1.0);
        assert_eq!(left_of(&of(10.0, 40.0, 0.0), &of(0.0, 40.0, 0.0)), 1.0);
    }
}
