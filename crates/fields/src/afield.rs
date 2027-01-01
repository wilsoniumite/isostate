//! What is seen of a day's work: the page [`board::AfieldLine`], for the picture.
//!
//! Nothing is reckoned here that was not reckoned when the work was done. A crop asked for so many
//! hours for the hectares that were gone over today (`grow`), the town's teams took their share of
//! them and its hands the rest (`town::hands`). Here the same hours are divided by the length of a
//! day, and what comes out are people and teams.

use crate::Fields;
use crate::given::*;
use crate::lay::*;
use crate::plot::*;
use crate::tools::*;
use crate::town::TownFarm;
use base::{ByMonth, rate};
use board::{AfieldLine, AtWork, Custom, FARM_WORK, FieldsPages, Growth, Night, Standing, Stubble, YardLine};
use facts::FarmWork;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// The kinds of work by their places among a farm's jobs.
const KINDS: [FarmWork; JOBS] = [
    FarmWork::Plough, FarmWork::Sow, FarmWork::Weed, FarmWork::Water, FarmWork::Reap, FarmWork::Lift, FarmWork::Pick, FarmWork::Hay,
    FarmWork::Thresh, FarmWork::Beasts, FarmWork::Fell, FarmWork::Cart, FarmWork::Other,
];
const _: () = assert!(JOBS == FARM_WORK);

/// Tracts that one thread takes at a time. Fewer are done before another has woken up.
const ROWS: usize = 1024;

/// Hectares felled, and made into fields, on one tract in about the last month; and what was last
/// brought in from each part of its ploughland.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Lately { pub felled: f32, pub cleared: f32, pub last: [Last; FIELDS_KEPT] }

/// Which crop, how many hectares were meant for it, on what part of them it stood, and the day of the
/// year on which it was ripe.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Last { pub crop: u16, pub reap: u16, pub ha: f32, pub stood: f32 }
impl Default for Last { fn default() -> Self { Self { crop: NONE, reap: 0, ha: 0.0, stood: 0.0 } } }

/// Hectares meant for a crop, and the part of them on which it stands.
fn stands(s: &Slot) -> (f32, f32) { let ha = s.ha.max(s.stands); (ha, if s.stage == Stage::Bare { 0.0 } else { s.stands / ha.max(1.0e-3) }) }

/// What teams did of a kind of work today: which helper did most, for old ones and new ones go side by
/// side, and the part of the work on level ground that all of them did.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Teams { pub helper: u16, pub part: f32 }
impl Default for Teams { fn default() -> Self { Self { helper: NONE, part: 0.0 } } }

/// Hectares that are made ready and sown in a day: a quarter quicker than it has to be, so that a
/// wet week can be made up.
pub fn sows_a_day(s: &Slot, sow_days: f32) -> f32 { ((s.todo + s.stands) / sow_days * 1.25).min(s.todo) }
/// The same by who does it, the farm that hires and the families on their own ground, each as far as
/// the seed reaches. Nobody ploughs what he cannot sow.
pub fn sown_by(s: &Slot, tf: &TownFarm, sow_days: f32, own: f32) -> [f32; 2] {
    let pace = sows_a_day(s, sow_days);
    let seeded = [tf.seeded.get(s.crop as usize), tf.small.seeded.get(s.crop as usize)].map(|x| x.copied().unwrap_or(1.0));
    [pace * (1.0 - own) * seeded[0], pace * own * seeded[1]]
}
/// Hectares that are brought in in a day.
pub fn reaps_a_day(s: &Slot, reap_days: f32) -> f32 { (s.stands / reap_days).min(s.todo) }
/// A thin crop is sooner cut, and asks for fewer hands.
pub fn heavy(s: &Slot, crop: &CropLay) -> f32 { 0.4 + 0.6 * s.gives / crop.yields.max(0.001) }

/// A month is forgotten bit by bit, and what is being brought in today will have left its stubble.
pub(crate) fn fade(f: &mut Fields) {
    f.lately.resize(f.farms.len(), Lately::default());
    f.lately.par_iter_mut().zip(&f.slots).with_min_len(ROWS).for_each(|(l, slots)| {
        (l.felled, l.cleared) = (l.felled * (1.0 - 1.0 / rate::MONTH as f32), l.cleared * (1.0 - 1.0 / rate::MONTH as f32));
        for (last, s) in l.last.iter_mut().zip(slots) {
            if s.stage == Stage::Ripe { let (ha, stood) = stands(s); *last = Last { crop: s.crop, reap: s.reap, ha, stood }; }
        }
    });
}
pub(crate) fn felled(f: &mut Fields, tract: u32, ha: f32) { if let Some(l) = f.lately.get_mut(tract as usize) { l.felled += ha; } }
pub(crate) fn cleared(f: &mut Fields, tract: usize, ha: f32) { if let Some(l) = f.lately.get_mut(tract) { l.cleared += ha; } }

pub(crate) fn post(f: &Fields, night: &Night, mine: &mut FieldsPages, custom: Custom) {
    let lay = &f.lay;
    let ready = lay.place.len().min(f.farms.len());
    let (sow_days, reap_days) = (night.givens.get(&SOW_DAYS) as f32, night.givens.get(&REAP_DAYS) as f32);
    let day_hours = cost::usual_day(night.givens, custom) as f32;
    let more = 1.0 + night.givens.get(&SMALL_HOURS) as f32;
    let weekday = night.day.of_week() as usize;
    mine.afield.grow_to(ready, AfieldLine::default());
    mine.afield.rows_mut().par_iter_mut().enumerate().take(ready).with_min_len(ROWS).for_each(|(i, line)| {
        // While nobody ploughs or reaps there one day is like the next: such a tract is written afresh
        // once a week, a seventh of them each night.
        let busy = f.slots[i].iter().any(|s| !s.is_free() && matches!(s.stage, Stage::Sowing | Stage::Ripe));
        let was = line.crops.iter().any(|c| matches!(c.growth, Growth::Sowing | Growth::Ripe));
        if !busy && !was && i % 7 != weekday { return; }
        line.crops.clear();
        line.left.clear();
        let l = f.lately.get(i).copied().unwrap_or_default();
        (line.felled, line.cleared, line.stumps) = (ByMonth::of(l.felled), ByMonth::of(l.cleared), f.farms[i].stumps);
        if f.farms[i].gone { return; }
        line.left.extend(l.last.iter().enumerate().filter(|(_, l)| l.ha > 0.01).filter_map(|(n, l)| lay.crops.get(l.crop as usize).map(|c| Stubble { crop: c.id, part: n as u8, ha: l.ha, stood: l.stood, reap: l.reap })));
        let tf = f.towns.get(f.town_of[i] as usize).filter(|t| t.alive);
        let level = lay.place[i].level;
        let own = f.farms[i].own;
        line.crops.extend(f.slots[i].iter().enumerate().filter(|(_, s)| !s.is_free() && s.ha > 0.01).map(|(n, s)| standing(lay, tf, level, [if n == COPPICE { 0.0 } else if s.stage == Stage::Sowing { own } else { s.families(n < FIELDS_KEPT, own) }, more], (n, s), sow_days, reap_days, day_hours)));
    });

    mine.yards.grow_to(f.towns.len(), YardLine::default());
    for (tf, line) in f.towns.iter().zip(mine.yards.rows_mut()) {
        if !tf.alive {
            if line.farmed_ha > 0.0 { *line = YardLine::default(); }
            continue;
        }
        yard(night, lay, tf, day_hours, line);
    }
    let mut sums = vec![[0.0f32; 2]; f.towns.len()];
    for (i, t) in f.town_of.iter().enumerate() {
        let Some(sum) = sums.get_mut(*t as usize) else { continue };
        sum[0] += f.ground[i][PLOUGH];
        sum[1] += f.lately.get(i).map_or(0.0, |l| l.felled);
    }
    for (sum, line) in sums.into_iter().zip(mine.yards.rows_mut()) { (line.tilled_ha, line.felled_ha) = (sum[0], ByMonth::of(sum[1])); }
}

/// So many hours of a job, as if all of them were done by hand, in people and teams: those of the farm
/// that hires, and those of the families on ground of their own.
fn at_work(lay: &Lay, tf: &TownFarm, job: usize, [ours, own]: [f32; 2], level: f32, day_hours: f32) -> Option<AtWork> {
    let hours = ours * tf.got[job] + own * tf.small.got[job];
    if hours <= 1.0e-3 { return None; }
    let t = tf.teams[job];
    let (mut hands, mut teams) = (hours, 0.0);
    if let Some(h) = lay.helpers.get(t.helper as usize) {
        let by_team = hours * level * t.part;
        // As well as they know it here.
        let does = [tf.tools[job], tf.olds[job]].into_iter().find(|k| k.helper == t.helper).map_or(h.does, |k| k.does);
        teams = by_team / does.max(1.0e-3);
        hands = hours - by_team + teams * h.mind;
    }
    Some(AtWork { kind: KINDS[job], hands: hands / day_hours, teams: teams / day_hours })
}

#[allow(clippy::too_many_arguments)]
fn standing(lay: &Lay, tf: Option<&TownFarm>, level: f32, [own, more]: [f32; 2], (n, s): (usize, &Slot), sow_days: f32, reap_days: f32, day_hours: f32) -> Standing {
    let crop = &lay.crops[s.crop as usize];
    let (ha, part) = stands(s);
    let (growth, done) = match s.stage {
        Stage::Bare => (Growth::Bare, 0.0),
        Stage::Sowing => (Growth::Sowing, part),
        Stage::Growing => (Growth::Growing, 1.0),
        Stage::Ripe => (Growth::Ripe, 1.0 - s.todo / s.stands.max(1.0e-3)),
    };
    let work = tf.map_or([None; 2], |tf| {
        // The families' part of it takes them more hours than it would take a great farm.
        let at = |job: usize, hours: f32| at_work(lay, tf, job, [hours * (1.0 - own), hours * own * more], level, day_hours);
        match s.stage {
            Stage::Bare => [None; 2],
            Stage::Sowing => {
                let sown = sown_by(s, tf, sow_days, own);
                [(PLOUGHING, s.to_open(sown)), (SOWING, sown)].map(|(job, [ours, theirs])| at_work(lay, tf, job, [crop.hours[job] * ours, crop.hours[job] * theirs * more], level, day_hours))
            }
            Stage::Growing => {
                let long = days_between(s.sow, s.reap) as f32;
                [WEEDING, WATERING].map(|job| at(job, crop.hours[job] / long * s.stands))
            }
            Stage::Ripe => {
                let ha = reaps_a_day(s, reap_days) * heavy(s, crop);
                let most = [REAPING, LIFTING, PICKING, HAYING].into_iter().filter(|job| crop.hours[*job] > 0.0).max_by(|a, b| crop.hours[*a].total_cmp(&crop.hours[*b]));
                [most.and_then(|job| at(job, crop.hours[job] * ha)), None]
            }
        }
    });
    Standing { crop: crop.id, part: n as u8, ha, stands: part, growth, done: done.clamp(0.0, 1.0), season: s.season(), sow: s.sow, reap: s.reap, work }
}

fn yard(night: &Night, lay: &Lay, tf: &TownFarm, day_hours: f32, line: &mut YardLine) {
    for (job, with) in line.with.iter_mut().enumerate() {
        *with = lay.helpers.get(tf.teams[job].helper as usize).filter(|_| tf.teams[job].part > 0.0).map(|h| h.helper as u16);
    }
    line.owns.clear();
    line.owns.extend(lay.tool_goods.iter().zip(&tf.fleet).filter(|(_, n)| **n >= 0.05).map(|(g, n)| (*g, *n)));
    line.ricks_t = tf.ricks.iter().chain(&tf.small.ricks).sum();
    let hay = lay.ids.hay.map(|k| lay.goods[k as usize]);
    line.hay_t = match (tf.store, hay) { (Some(s), Some(g)) => night.books.has(s, g).to_f64() as f32, _ => 0.0 } + tf.small.rough;
    line.farmed_ha = tf.farmed_ha;
    let at = |job: usize, kind: FarmWork| {
        let (needs, level) = ([tf.need[job], tf.small.need[job]], tf.level[job] + tf.small.level[job]);
        at_work(lay, tf, job, needs, level / (needs[0] + needs[1]).max(1.0e-3), day_hours)
    }.unwrap_or(AtWork { kind, ..AtWork::default() });
    line.threshing = at(THRESHING, FarmWork::Thresh);
    line.beasts = at(BEASTS, FarmWork::Beasts);
    line.felling = at(FELLING, FarmWork::Fell);
}
