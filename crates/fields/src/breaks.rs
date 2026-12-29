//! Breaking new ground (design page 14, "Who breaks new ground").
//!
//! A hectare of forest takes 420 hours before anything grows on it and one of grass 130. So ground stays what it was until somebody
//! has given it those hours, and what is broken then is his who broke it: a field of their own for families, more ground for the farm
//! that hires.
//!
//! * **Who.** Families on ground they work already, beside that; families who go out to live on the waste ([`crate::held::claim`]); and the farm that
//!   hires. Each reckons an hour at what it costs him ([`crate::choose`]): the farm at the wage, a family at what the same hour would
//!   bring it elsewhere, which is little in winter.
//! * **How much.** Each decides once a year, on the day of the tract, and plans no more than can be done until he sits down again: the
//!   farm as far as its coin reaches beyond the wages of the harvest, the families as far as they have idle hands, and no more ground than they could
//!   keep afterwards. What he has comes first: whoever did not come to all that his fields asked for has so many hands less for new ones.
//!   What is not done within the year is forgotten, and he thinks of it anew.
//! * **When.** In the hours that are left of a day when everything else is done ([`crate::town::hands`]). What stands ready is turned over once in some
//!   weeks.
//!
//! It was once the farm that hires which owed all hours of clearing in a town, whoever held the ground, and the ground bore at
//! once. Where that farm was poor the list grew to decades of work, and as long as it was longer than forty days nobody in the town was
//! allowed to break anything, with two thirds of an hour a day idle for each grown person among the farmers and good land wild beside their fields.

use crate::Fields;
use crate::held::{self, fields_of};
use crate::plot::*;
use crate::town::{TownFarm, WORKING};
use base::*;
use board::{Look, Tray};
use serde::{Deserialize, Serialize};

/// Who breaks it, and has it then. A place in [`TownFarm::breaks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Whose {
    /// The farm that hires.
    Farm,
    /// Families who hold ground here already, or who look for some near by.
    Families,
    /// Those who have gone out to live here. It is theirs from the day on which they staked it out.
    Claim,
}

/// A piece of ground that is being broken.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Break {
    /// Out of what, and for what: places in [`Ground`].
    pub from: u8,
    pub to: u8,
    pub whose: Whose,
    /// The crop that is to stand on it for years, if it is one of that kind.
    pub what: u16,
    /// Hectares that are not turned over yet, and hours of work that all of them still want.
    pub ha: f32,
    pub left: f32,
    /// Hours for one of them from the beginning to the end.
    pub each: f32,
}

impl Break {
    fn done(&self) -> f32 { (self.ha - self.left / self.each.max(1.0)).clamp(0.0, self.ha) }
    fn side(&self) -> usize { (self.whose != Whose::Farm) as usize }
}

/// Days in which a gang would like to be through with what it has begun.
pub(crate) const SEASON: f32 = 40.0;
/// Days from one time on which what is ready is turned over to the next.
const TURNED_EVERY: i32 = 30;

/// Hectares of the waste of a tract that somebody has staked out for himself, for one use or, without one, for any.
pub(crate) fn staked(f: &Fields, i: usize, to: Option<usize>) -> f32 {
    f.breaks.get(&(i as u32)).map_or(0.0, |list| list.iter().filter(|b| b.whose == Whose::Claim && to.is_none_or(|t| t == b.to as usize)).map(|b| b.ha).sum())
}

/// The hours that were given to it today, and what is ready. After the hands have been put to work.
pub(crate) fn day(f: &mut Fields, look: &Look, tray: &mut Tray) {
    // Of all that waits this morning, what was staked out yesterday and what came over with its tract from another town among it: else the hours of the few that
    // were counted last night would be given to the others as well.
    sums(f);
    let part = |done: f32, all: f32| if all > 0.0 { (done / all).min(1.0) } else { 0.0 };
    let share: Vec<[f32; 2]> = f.towns.iter().map(|t| [part(t.broke[0], t.breaks[0]), part(t.broke[1], t.breaks[1] + t.breaks[2])]).collect();
    let Fields { breaks, town_of, .. } = f;
    let mut ready: Vec<u32> = Vec::new();
    for (i, list) in breaks.iter_mut() {
        let Some(share) = share.get(town_of[*i as usize] as usize) else { continue };
        for b in list { b.left *= 1.0 - share[b.side()]; }
        if (look.day.0 + *i as i32).rem_euclid(TURNED_EVERY) == 0 { ready.push(*i); }
    }
    for i in ready { turned(f, look, i as usize, tray); }
    sums(f);
}

/// How much of it waits in each town.
fn sums(f: &mut Fields) {
    let Fields { breaks, town_of, towns, .. } = f;
    for t in towns.iter_mut() { (t.breaks, t.small.takes) = ([0.0; 3], [0.0; 2]); }
    for (i, list) in breaks.iter() {
        let Some(t) = towns.get_mut(town_of[*i as usize] as usize) else { continue };
        for b in list {
            t.breaks[b.whose as usize] += b.left;
            if b.whose != Whose::Farm { t.small.takes[(b.whose == Whose::Claim) as usize] += b.ha; }
        }
    }
}

/// What a farmer means to break in the year to come, in the place of what he had meant to and has not. Several decide on one day: each can
/// promise only the hours that those before him have left.
pub(crate) fn plan(f: &mut Fields, i: usize, wants: &[Break], town: TownId) {
    let list = f.breaks.entry(i as u32).or_default();
    list.retain(|b| b.whose == Whose::Claim);
    if let Some(tf) = f.towns.get_mut(town.index()) {
        for b in wants {
            let could = &mut tf.could[b.side()];
            // Hedges round a common are asked for by the law and not by whoever has time.
            let part = if b.from as usize == COMMON { 1.0 } else { (*could / b.left.max(1e-3)).clamp(0.0, 1.0) };
            if b.ha * part < 0.1 { continue; }
            *could = (*could - b.left * part).max(0.0);
            let b = Break { ha: b.ha * part, left: b.left * part, ..*b };
            if b.whose == Whose::Farm {
                // It was found to pay at the wage of today.
                let all = tf.backlog + tf.breaks[0];
                tf.cleared_at = (tf.cleared_at * all + tf.wage * b.left) / (all + b.left).max(1e-6);
            }
            tf.breaks[b.whose as usize] += b.left;
            list.push(b);
        }
    }
    if list.is_empty() { f.breaks.remove(&(i as u32)); }
}

/// A family stakes out a piece of the waste. It is told to nobody else from now on.
pub(crate) fn stake(f: &mut Fields, i: usize, to: usize, ha: f32, each: f32) {
    if ha <= 0.0 { return; }
    let list = f.breaks.entry(i as u32).or_default();
    match list.iter_mut().find(|b| b.whose == Whose::Claim && b.to as usize == to) {
        Some(b) => (b.each, b.ha, b.left) = ((b.each * b.ha + each * ha) / (b.ha + ha), b.ha + ha, b.left + each * ha),
        None => list.push(Break { from: WILD as u8, to: to as u8, whose: Whose::Claim, what: NONE, ha, left: each * ha, each }),
    }
}

/// Turns over what has had its hours on one tract.
pub(crate) fn turned(f: &mut Fields, look: &Look, i: usize, tray: &mut Tray) {
    let Some(mut list) = f.breaks.remove(&(i as u32)) else { return };
    let town = f.town_of[i];
    if f.farms[i].gone || f.water[i] || town == NOWHERE { return; }
    for b in &mut list {
        // A works, a street or a lake may have taken some of it.
        let there = f.ground[i][b.from as usize];
        if b.ha > there { (b.left, b.ha) = (b.left * there / b.ha.max(1e-6), there); }
        let ready = b.done();
        // The last corner goes with the rest.
        let ready = if b.ha - ready < 0.05 { b.ha } else { ready };
        if ready < 0.1 && ready < b.ha { continue; }
        one(f, look, i, *b, ready, TownId(town), tray);
        (b.left, b.ha) = ((b.left - (ready - b.done()) * b.each).max(0.0), b.ha - ready);
    }
    list.retain(|b| b.ha > 0.02);
    if !list.is_empty() { f.breaks.insert(i as u32, list); }
}

/// So many hectares are ready: they become what they were broken for, and belong to whoever broke them.
fn one(f: &mut Fields, look: &Look, i: usize, b: Break, ha: f32, town: TownId, tray: &mut Tray) {
    let (from, to) = (b.from as usize, b.to as usize);
    let thick = held::thick(f, i);
    let (was, before, grass) = (f.ground[i][from], fields_of(&f.ground[i]), f.ground[i][PASTURE] + f.ground[i][COMMON]);
    let grazed = crate::takes::beasts_on(look, f, i, town, f.farms[i].own);
    crate::ground::turn(f, look, i, from, to, ha, town, tray);
    let broken = was - f.ground[i][from];
    if broken <= 0.0 { return; }
    let fields = (fields_of(&f.ground[i]) - before).max(0.0);

    // The trees.
    let felled = if matches!(from, WILD | IDLE | WOOD) { broken * thick } else { 0.0 };
    if felled > 0.0 {
        if b.whose == Whose::Claim {
            held::burns(f, look, i, felled);
        } else {
            crate::ground::clear(f, i, felled, town, b.whose == Whose::Families);
            crate::afield::cleared(f, i, felled);
            f.farms[i].stumps += felled * look.given(&cost::given::CLEAR_STUMPS) as f32;
        }
    }
    if to == PLANTED && b.what == NONE { f.woods[i].rows[0] += broken; }

    // Whose it is. What was common is divided by the law, and not by who hedges it.
    if from != COMMON && fields > 0.0 {
        let own = &mut f.farms[i].own;
        *own = (*own * before + if b.whose == Whose::Farm { 0.0 } else { fields }) / (before + fields);
    }
    // One herd grazes on all the grass of a tract. Whoever has more of that now has not bought a cow by it.
    let shifts = crate::takes::beasts_on(look, f, i, town, f.farms[i].own) - grazed;
    if let Some(tf) = f.towns.get_mut(town.index()) { tf.small.turned += shifts; }
    if let Some(tf) = f.towns.get_mut(town.index()) {
        match b.whose {
            Whose::Farm => if from == WILD { tf.won += broken; },
            _ if from == COMMON => {}
            _ => theirs(tf, fields, b.whose == Whose::Claim),
        }
    }

    if f.farms[i].plan.iter().all(|p| p.0 == NONE) { f.farms[i].plan = held::eats_first(f, i); }
    // What was meant for the grass that was there is meant for all of it.
    let more = (f.ground[i][PASTURE] + f.ground[i][COMMON]) / grass.max(0.1);
    if more > 1.0 && grass > 0.5 {
        for h in f.lives[i].herds.iter_mut().filter(|h| h.kind != NONE && !f.lay.herds[h.kind as usize].shed) { h.want *= more; }
    }
    let what = |cover: usize| (to == cover && b.what != NONE).then_some(b.what);
    crate::ground::standing(f, i, [what(MEADOW), what(ORCHARD), what(PLANTED)]);
}

/// Families have broken so many hectares. Those who had staked them out have them, and the rest is there for whoever has idle hands
/// ([`held::share_out`]). All of it is their own, and no landlord has a part of it.
fn theirs(tf: &mut TownFarm, ha: f32, claimed: bool) {
    tf.let_share *= (tf.farmed_ha / (tf.farmed_ha + ha).max(1e-6)).min(1.0);
    tf.farmed_ha += ha;
    let s = &mut tf.small;
    s.ha += ha;
    let all: f32 = if claimed { s.held.iter().map(|h| h.claims).sum() } else { 0.0 };
    let goes = ha.min(all);
    if goes > 0.0 {
        for h in s.held.iter_mut().filter(|h| h.claims > 0.0) {
            let n = goes * h.claims / all;
            // He has no seed for it yet, and it bears when he has sown it.
            (h.care, h.seed) = ((h.care * h.ha + n) / (h.ha + n), h.seed * h.ha / (h.ha + n));
            (h.ha, h.owned, h.claims) = (h.ha + n, h.owned + n, (h.claims - n).max(0.0));
        }
    }
    s.open = [s.open[0] + ha - goes, s.open[1] + ha - goes];
    if !claimed { s.fresh += ha; }
}

/// A tract was cut into others: each has its part of it, by area.
pub(crate) fn split(f: &mut Fields, i: usize, into: &[(usize, f32)]) {
    let Some(list) = f.breaks.remove(&(i as u32)) else { return };
    for (k, part) in into { f.breaks.insert(*k as u32, list.iter().map(|b| Break { ha: b.ha * part, left: b.left * part, ..*b }).collect()); }
}

/// Once a week: how many hours the families of a town could still promise to new ground within a year, and who of them gives how many in the
/// week that comes. `heads` are the groups that live from the land here.
pub(crate) fn week(look: &Look, town: TownId, tf: &TownFarm, s: &mut held::Small) -> f32 {
    let year = DAYS as f32;
    let on_land: Vec<(GroupId, &board::GroupLine)> = look.board.groups_in(town).filter(|(_, g)| g.lives_on == board::LivesOn::Land).collect();
    let (over, worth) = on_land.iter().map(|(_, g)| (g.spare_hours.max(0.0), g.hour.max(0.0))).fold((0.0f32, 0.0f32), |a, (n, hour)| (a.0 + n, a.1 + n * hour));
    let idle = over * WORKING + tf.broke[1];
    s.idle = if s.idle <= 0.0 { idle } else { s.idle + (idle - s.idle) * 7.0 / year };
    if over > 0.0 { let now = worth / over; s.over_at = if s.over_at <= 0.0 { now } else { s.over_at + (now - s.over_at) * 7.0 / year }; }
    s.fresh *= 1.0 - 7.0 / year;

    let lacks: f32 = s.held.iter().map(held::badly_kept).sum();
    s.keeps = s.idle * year / s.a_hectare.max(20.0) - lacks;

    // What somebody has staked out on land that has come under another town, or that a lake has covered, is no longer his here.
    let staked: f32 = s.held.iter().map(|h| h.claims).sum();
    if staked > s.takes[1] { let by = s.takes[1] / staked; for h in &mut s.held { h.claims *= by; } }
    let staked = staked.min(s.takes[1]);

    // Whoever has staked out a piece works on that. On the rest work those who have idle hands, for they get it.
    let a_day = |hours: f32| hours / SEASON / WORKING;
    let free = |g: &board::GroupLine, h: f32| g.spare_hours.max(0.0) + h.min(g.own_hours.max(0.0));
    let mut hands: Vec<(GroupId, f32)> = Vec::new();
    if tf.breaks[1] > 0.0 || staked <= 0.0 && tf.breaks[2] > 0.0 {
        for (id, g) in &on_land {
            let had = s.held.binary_search_by_key(id, |h| h.group).map_or(0.0, |n| s.held[n].breaks);
            let n = free(g, had);
            if n > 0.0 { hands.push((*id, n)); }
        }
    }
    for h in &mut s.held { h.breaks = if staked > 0.0 { a_day(tf.breaks[2]) * h.claims / staked } else { 0.0 }; }
    let all: f32 = hands.iter().map(|h| h.1).sum();
    let rest = a_day(tf.breaks[1] + if staked > 0.0 { 0.0 } else { tf.breaks[2] });
    for (id, n) in hands { s.row(id).breaks += rest * n / all; }
    (s.idle * year - tf.breaks[1] - tf.breaks[2]).max(0.0)
}
