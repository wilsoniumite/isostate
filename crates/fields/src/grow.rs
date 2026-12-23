//! One day on every tract: ground gives back, trees grow, grass comes up and is eaten,
//! crops are sown, stand, ripen and are reaped, beasts are born and sold, snow falls and
//! melts.
//!
//! Everything here goes on by a day's worth each day, so no morning of the year is heavier
//! than another. All tracts are walked at once in several threads. What they need and what
//! they bring in is summed by town, always in the order of the tracts.
//!
//! How much gets done depends on the hands a town had for each kind of work
//! (`TownFarm::got`). Too few at harvest, and the corn stands and sheds.

use crate::Fields;
use crate::given::*;
use crate::lay::*;
use crate::plot::*;
use crate::sky::Sky;
use crate::soil::{self, SoilRules};
use crate::tools::*;
use crate::town::TownFarm;
use base::*;
use board::Look;
use rayon::prelude::*;

const CHUNK: usize = 1024;

/// What the tracts of one town needed and brought in today.
#[derive(Clone, Debug, Default)]
pub struct TownDay {
    pub town: u32,
    /// Hand hours wanted for each job, and those of them on ground level enough for machines.
    pub need: [f32; JOBS],
    pub level: [f32; JOBS],
    /// Dry tonnes wanted from the barn, in place of grass and as corn.
    pub hay: f32,
    pub corn: f32,
    /// Dung from tracts that have no field to put it on.
    pub dung: f32,
    /// Tonnes reaped, by crop, and tonnes that stand ripe tonight.
    pub reaped: Vec<f32>,
    pub ripe: Vec<f32>,
    /// By herd: grown beasts, those parted with today, those still wanted, those put to a
    /// new flock today.
    pub heads: Vec<f32>,
    pub off: Vec<f32>,
    pub short: Vec<f32>,
    pub placed: Vec<f32>,
    /// Of those, the young that were killed in their first weeks today.
    pub calves: Vec<f32>,
    /// Dry tonnes that herds did not find where they stood, and what stood ready to be bitten
    /// elsewhere and was not.
    pub lacked: f32,
    pub spare: f32,
    /// Of the first of them and of those found elsewhere, what fell in months without growth.
    pub winter: [f32; 2],
    /// Harvest of today and what it would have been in a usual year, in pounds.
    pub harvest: [f32; 2],
}

impl TownDay {
    fn of(town: u32, lay: &Lay) -> Self {
        let herds = || vec![0.0; lay.herds.len()];
        let crops = || vec![0.0; lay.crops.len()];
        Self { town, reaped: crops(), ripe: crops(), heads: herds(), off: herds(), short: herds(), placed: herds(), calves: herds(), ..Self::default() }
    }
    fn add(&mut self, o: &TownDay) {
        let sum = |a: &mut [f32], b: &[f32]| a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        sum(&mut self.need, &o.need);
        sum(&mut self.level, &o.level);
        sum(&mut self.reaped, &o.reaped);
        sum(&mut self.ripe, &o.ripe);
        sum(&mut self.heads, &o.heads);
        sum(&mut self.off, &o.off);
        sum(&mut self.short, &o.short);
        sum(&mut self.placed, &o.placed);
        sum(&mut self.calves, &o.calves);
        sum(&mut self.harvest, &o.harvest);
        self.lacked += o.lacked;
        for k in 0..2 { self.winter[k] += o.winter[k]; }
        self.spare += o.spare;
        self.hay += o.hay;
        self.corn += o.corn;
        self.dung += o.dung;
    }
    fn work(&mut self, job: usize, hours: f32, level: f32) {
        self.need[job] += hours;
        self.level[job] += hours * level;
    }
}

/// Givens read once for the whole day.
struct Rules {
    soil: SoilRules,
    sow_days: i32,
    reap_days: f32,
    sheds: f32,
    warmth: f32,
    scrub: f32,
    grass: f32,
    wilts: f32,
    full: f32,
    bite: f32,
    buried: f32,
    stops: f32,
    worn: f32,
    heals: f32,
    wild: f32,
    fish: f32,
    grass_fixes: f64,
    sours: f32,
    kept: f32,
    dung: [f32; 3],
    lives: f32,
    starves: f32,
    scraps: f32,
    killed_off: f32,
    snow_mm: f32,
    melts: f32,
}

impl Rules {
    fn read(look: &Look) -> Self {
        let g = |x: &Given| look.given(x) as f32;
        Self {
            soil: SoilRules::of(look.givens),
            sow_days: look.given(&SOW_DAYS) as i32,
            reap_days: g(&REAP_DAYS),
            sheds: g(&SHEDS),
            warmth: g(&SKY_WARMTH),
            scrub: g(&SCRUB_YEARS),
            grass: g(&GRASS_BEST),
            wilts: g(&GRASS_WILTS),
            full: g(&GRASS_FULL),
            bite: g(&GRASS_BITE),
            buried: g(&SNOW_BURIES),
            stops: g(&GRASS_STOPS),
            worn: g(&TURF_WORN),
            heals: g(&TURF_HEALS),
            wild: g(&WILD_GROWS),
            fish: g(&FISH_GROWS),
            grass_fixes: look.given(&GRASS_FIXES),
            sours: g(&SOURS_YEARS),
            kept: g(&DUNG_KEPT),
            dung: [g(&DUNG_N), g(&DUNG_P), g(&DUNG_K)],
            lives: g(&YOUNG_LIVE),
            starves: g(&STARVES),
            scraps: g(&SCRAPS_T),
            killed_off: g(&KILLED_OFF_DAYS).max(1.0),
            snow_mm: g(&SNOW_MM),
            melts: g(&SNOW_MELTS),
        }
    }
}

/// How this weather serves a crop beside a usual year, 1 being usual. `rain` is a share of
/// the usual, `warm` degrees over it.
pub fn weather(rules: &SoilRules, limits: &facts::Limits, p: &Place, rain: f64, warm: f64, watered: f64) -> f64 {
    let usual = rain_fit(limits, p.rain_year as f64).max(0.03);
    let edge = (rain_fit(limits, p.rain_year as f64 * rain) / usual).min(1.0 / usual);
    let far = rain - 1.0;
    // Even in the middle of its range a crop is grown for the weather it usually gets.
    let strays = maths::exp(-rules.strays * far * far);
    let by_rain = maths::lerp(edge * strays, 1.0, watered);
    let heat = warm_fit(limits, (p.warmest as f64) + warm) / warm_fit(limits, p.warmest as f64).max(0.03);
    by_rain * heat.min(1.5)
}

/// What stands on a slot, in tonnes a hectare, if the rest of its season is usual.
///
/// Gives also what a usual year would have made of it.
pub fn stands_for(rules: &SoilRules, lay: &Lay, tract: usize, works: [f64; 3], soil: &Soil, s: &Slot, tf: &TownFarm, share: f32) -> (f64, f64) {
    let c = s.crop as usize;
    let crop = &lay.crops[c];
    let b = soil::bears(rules, lay, tract, works, soil, c, tf.yields.get(c).copied().unwrap_or(1.0) as f64);
    let n = s.days.max(1) as f64;
    let sky = weather(rules, &crop.limits, &lay.place[tract], s.rain as f64 / n, s.warm as f64 / n, works[1]);
    let tended = 1.0 - rules.weeds * (1.0 - s.care as f64 / n).clamp(0.0, 1.0);
    let again = if crop.cover == PLOUGH { 1.0 - rules.again * share as f64 } else { 1.0 };
    let usual = b.tonnes * again * s.bears as f64;
    (usual * sky * tended, usual)
}

pub(crate) fn day(f: &mut Fields, look: &Look, sky: &Sky) -> Vec<TownDay> {
    let rules = Rules::read(look);
    let today = look.day.of_year();
    let Fields { farms, town_of, ground, soils, slots, lives, woods, towns, lay, .. } = f;
    let (farms, town_of, ground, towns, lay) = (&*farms, &*town_of, &*ground, &*towns, &*lay);

    let parts: Vec<Vec<TownDay>> = (soils.par_chunks_mut(CHUNK), slots.par_chunks_mut(CHUNK), lives.par_chunks_mut(CHUNK), woods.par_chunks_mut(CHUNK))
        .into_par_iter()
        .enumerate()
        .map(|(k, (soils, slots, lives, woods))| {
            let mut sums: Vec<TownDay> = Vec::new();
            for n in 0..soils.len() {
                let i = k * CHUNK + n;
                let p = &lay.place[i];
                let live = &mut lives[n];
                if p.fish > 0.0 {
                    // Fewest when it is empty, none when it is full, most at half.
                    let there = live.fish.max(p.fish * 0.01);
                    live.fish += there * rules.fish / DAYS as f32 * (1.0 - live.fish / p.fish);
                }
                if p.water || farms[i].gone { continue; }
                let (strays, warm) = sky.over(p.under, p.mix);
                let now = Today {
                    rain: (1.0 + p.swing * strays).max(0.05),
                    warm: warm * rules.warmth,
                    c: sky.of_month(&lay.warmth[i]) + warm * rules.warmth,
                    mm: 0.0,
                    day: today,
                };
                let now = Today { mm: sky.of_month(&lay.rain[i]) * now.rain, ..now };
                let g = &ground[i];
                snow(&rules, live, &now);
                trees(&rules, lay, p, g, &mut woods[n], towns.get(town_of[i] as usize));
                wild(&rules, g, farms[i].area_ha, live);

                let t = town_of[i];
                let Some(tf) = towns.get(t as usize) else { continue };
                if farmed(g) <= 0.0 && live.herds.iter().all(|h| h.kind == NONE) { continue; }
                let at = match sums.iter().rposition(|s| s.town == t) {
                    Some(at) => at,
                    None => {
                        sums.push(TownDay::of(t, lay));
                        sums.len() - 1
                    }
                };
                let sum = &mut sums[at];
                rests(&rules, p, g, tf, &mut soils[n]);
                crops(&rules, lay, i, &farms[i], g, tf, &mut soils[n], &mut slots[n], &now, sum);
                beasts(&rules, lay, p, g, tf, &mut soils[n], &slots[n], live, &now, sum);
            }
            sums
        })
        .collect();

    let mut whole: Vec<TownDay> = (0..towns.len()).map(|t| TownDay::of(t as u32, lay)).collect();
    for sum in parts.iter().flatten() { whole[sum.town as usize].add(sum); }
    whole
}

/// The weather over one tract today.
#[derive(Clone, Copy)]
struct Today {
    /// Rain beside the usual, degrees over the usual, warmth, and rain at a month's pace.
    rain: f32,
    warm: f32,
    c: f32,
    mm: f32,
    day: i32,
}

fn snow(r: &Rules, live: &mut Live, now: &Today) {
    if now.c < 0.0 {
        live.snow = (live.snow + now.mm / 30.0 / r.snow_mm).min(1.0);
    } else {
        live.snow = (live.snow - now.c * r.melts).max(0.0);
    }
}

/// Every wood grows older by a day, and trees come back on ground that is left alone.
fn trees(r: &Rules, lay: &Lay, p: &Place, g: &Ground, w: &mut Woods, tf: Option<&TownFarm>) {
    let care = tf.map_or(1.0, |t| t.grows);
    let older = |ages: &mut [f32; AGES], years: f32, by: f32| {
        let step = (RIPE + 1) as f32 / (years * DAYS as f32) * by;
        for a in (0..AGES - 1).rev() {
            let go = ages[a] * step;
            ages[a] -= go;
            ages[a + 1] += go;
        }
    };
    if let Some(Some((_, years))) = lay.kinds.get(w.kind as usize) {
        let held = g[WOOD] / (g[WOOD] + g[WILD] + g[IDLE]).max(0.01);
        older(&mut w.ages, *years, 1.0 + (care - 1.0) * held);
        // A wood takes only so much of the ground; the rest is glade, rock and heath.
        let room = (g[WILD] + g[IDLE] + g[WOOD]) * p.trees;
        let stand: f32 = w.ages.iter().sum();
        if stand < room { w.ages[0] += (room - stand) / (r.scrub * DAYS as f32); }
    }
    if let Some(Some((_, years))) = lay.kinds.get(w.plant as usize) { older(&mut w.rows, *years, care); }
}

/// Wild animals fill what room is left to them.
fn wild(r: &Rules, g: &Ground, area_ha: f32, live: &mut Live) {
    let left = g[WILD] + g[WOOD] + 0.6 * g[IDLE] + 0.5 * g[PLANTED] + 0.3 * g[COMMON] + 0.05 * (g[PASTURE] + g[MEADOW] + g[PLOUGH]);
    let room = (left / area_ha.max(0.01)).clamp(0.0, 1.0);
    let there = live.wild.max(0.01);
    live.wild = (live.wild + r.wild / DAYS as f32 * there * (1.0 - there / room.max(0.005))).clamp(0.0, 1.0);
}

/// What the ground gives back, and what the rain washes out.
fn rests(r: &Rules, p: &Place, g: &Ground, tf: &TownFarm, soil: &mut Soil) {
    let ha = tilled(g) as f64;
    let year = DAYS as f64;
    let good = 0.35 + 1.1 * p.good as f64;
    for j in 0..3 {
        let mut back = r.soil.back[j] * good * tf.back as f64;
        // Clover comes into an old meadow by itself.
        if j == 0 && ha > 0.0 { back += r.grass_fixes * g[MEADOW] as f64 / ha; }
        let pool = soil.food[j] as f64;
        soil.food[j] = (pool + (back - pool * r.soil.lost[j]) / year).max(0.0) as f32;
    }
    if p.limy { soil.sweet = 1.0; } else { soil.sweet = (soil.sweet - soil.sweet / (r.sours * DAYS as f32)).max(0.0); }
}

#[allow(clippy::too_many_arguments)]
fn crops(r: &Rules, lay: &Lay, i: usize, farm: &Farm, g: &Ground, tf: &TownFarm, soil: &mut Soil, slots: &mut [Slot; SLOTS], now: &Today, sum: &mut TownDay) {
    let p = &lay.place[i];
    let mut used: f32 = slots[..FIELDS_KEPT].iter().map(Slot::takes).sum();
    let ha_fed = tilled(g).max(0.1);
    for n in 0..SLOTS {
        let s = &mut slots[n];
        if s.is_free() { continue; }
        let crop = &lay.crops[s.crop as usize];
        let yearly = n < FIELDS_KEPT;
        match s.stage {
            Stage::Bare => {
                // Ground is opened from some weeks before its day to some weeks after.
                let since = (now.day - s.sow as i32 + r.sow_days * 2 / 3).rem_euclid(DAYS);
                if since >= r.sow_days / 2 || s.ha <= 0.01 { continue; }
                let ha = s.ha.min(g[PLOUGH] - used);
                if ha <= 0.01 { continue; }
                used += ha;
                *s = Slot { stage: Stage::Sowing, todo: ha, stands: 0.0, rain: 0.0, warm: 0.0, care: 0.0, days: 0, bears: 1.0, gives: 0.0, ..*s };
            }
            Stage::Sowing => {
                let since = (now.day - s.sow as i32 + r.sow_days * 2 / 3).rem_euclid(DAYS);
                // A quarter quicker than it has to be, so that a wet week can be made up.
                let pace = ((s.todo + s.stands) / r.sow_days as f32 * 1.25).min(s.todo);
                sum.work(PLOUGHING, crop.hours[PLOUGHING] * pace, p.level);
                sum.work(SOWING, crop.hours[SOWING] * pace, p.level);
                let ploughs = crop.hours[PLOUGHING] > 0.0;
                let done = pace * if ploughs { tf.got[PLOUGHING].min(tf.got[SOWING]) } else { tf.got[SOWING] };
                s.todo -= done;
                s.stands += done;
                if s.todo <= 0.01 || since >= r.sow_days {
                    // What was not sown in its weeks is not sown this year.
                    s.todo = 0.0;
                    s.stage = if s.stands > 0.01 { Stage::Growing } else { Stage::Bare };
                }
            }
            Stage::Growing => {
                s.days = s.days.saturating_add(1);
                s.rain += now.rain;
                s.warm += now.warm;
                if !yearly && s.bears < 1.0 { s.bears = (s.bears + 1.0 / (crop.waits.max(0.5) * DAYS as f32)).min(1.0); }
                let long = days_between(s.sow, s.reap) as f32;
                let upkeep = if yearly { 0.0 } else { (crop.hours[PLOUGHING] + crop.hours[SOWING]) / DAYS as f32 };
                let (weed, water) = (crop.hours[WEEDING] / long + upkeep, crop.hours[WATERING] / long);
                sum.work(WEEDING, weed * s.stands, p.level);
                sum.work(WATERING, water * s.stands, p.level);
                s.care += if weed + water > 0.0 { (weed * tf.got[WEEDING] + water * tf.got[WATERING]) / (weed + water) } else { 1.0 };
                let since = (now.day - s.reap as i32).rem_euclid(DAYS);
                if since < 45 && s.days >= if yearly { 30 } else { 60 } {
                    let share = if yearly { s.stands / g[PLOUGH].max(0.1) } else { 0.0 };
                    let (tonnes, _) = stands_for(&r.soil, lay, i, farm.works(tilled(g)), soil, s, tf, share);
                    s.gives = tonnes as f32;
                    s.todo = s.stands;
                    s.stage = Stage::Ripe;
                }
            }
            Stage::Ripe => {
                let since = (now.day - s.reap as i32).rem_euclid(DAYS);
                let pace = (s.stands / r.reap_days).min(s.todo);
                // A thin crop is sooner cut, and asks for fewer hands.
                let heavy = 0.4 + 0.6 * s.gives / crop.yields.max(0.001);
                let mut got = 1.0f32;
                for job in [REAPING, LIFTING, PICKING, HAYING] {
                    if crop.hours[job] <= 0.0 { continue; }
                    sum.work(job, crop.hours[job] * heavy * pace, p.level);
                    got = got.min(tf.got[job]);
                }
                let done = pace * got;
                let tonnes = done * s.gives;
                s.todo -= done;
                for j in 0..3 {
                    // Only what was sown on fed ground is taken from it; a wood feeds itself.
                    if n != COPPICE { soil.food[j] = (soil.food[j] - tonnes * crop.npk[j] / ha_fed).max(0.0); }
                }
                sum.reaped[s.crop as usize] += tonnes * (1.0 - crop.seed);
                let price = tf.prices.get(crop.gives[0].0 as usize).copied().unwrap_or(0.0);
                let usual = tonnes as f64 / weather(&r.soil, &crop.limits, p, s.rain as f64 / s.days.max(1) as f64, s.warm as f64 / s.days.max(1) as f64, farm.works(tilled(g))[1]).max(0.05);
                sum.harvest[0] += tonnes * price;
                sum.harvest[1] += usual as f32 * price;
                // Every day it stands it sheds, and in a wet week it sprouts and rots.
                s.gives *= 1.0 - r.sheds * (0.4 + 0.6 * now.rain * now.rain);
                if s.todo <= 0.01 || since > 75 {
                    s.todo = 0.0;
                    s.days = if yearly { s.days } else { 0 };
                    s.stage = if yearly { Stage::Bare } else { Stage::Growing };
                    if yearly {
                        s.stands = 0.0;
                    } else {
                        (s.rain, s.warm, s.care) = (0.0, 0.0, 0.0);
                        s.stands = s.ha;
                    }
                }
            }
        }
        // What stands ready is as good as in the rick to whoever reckons how long it must last.
        if s.stage == Stage::Ripe { sum.ripe[s.crop as usize] += s.todo * s.gives * (1.0 - crop.seed); }
    }
}

#[allow(clippy::too_many_arguments)]
fn beasts(r: &Rules, lay: &Lay, p: &Place, g: &Ground, tf: &TownFarm, soil: &mut Soil, slots: &[Slot; SLOTS], live: &mut Live, now: &Today, sum: &mut TownDay) {
    // Grass on pastures and commons, a little on stubble and fallow, in open woods, and on
    // the meadow after the hay is in.
    let under_crop: f32 = slots[..FIELDS_KEPT].iter().map(Slot::takes).sum();
    let mown = slots[HAY].days < 120;
    let ha = g[PASTURE] + g[COMMON] + 0.35 * (g[PLOUGH] - under_crop).max(0.0) + 0.5 * g[IDLE] + 0.12 * g[WOOD] + if mown { 0.6 * g[MEADOW] } else { 0.0 };
    let grows = grass_grows(now.c, now.mm, p.wet) * r.grass * p.grass_fed * (0.5 + 0.7 * p.good) * (0.35 + 0.65 * live.turf);
    live.sward = (live.sward + grows * (1.0 - live.sward / r.full).max(0.0) - live.sward * r.wilts).max(0.0);
    // Other people's herds, that found nothing where they stood. Nobody lets them bite it short.
    // Nor is there anything to be had under snow, but for what sheep scrape free.
    let open = 1.0 - live.snow * r.buried;
    let left = if live.sward > 2.0 * r.worn { ha * live.sward * r.bite * open } else { 0.0 };
    if live.herds.iter().all(|h| h.kind == NONE) {
        sum.spare += left;
        if ha > 0.0 { live.sward -= left * tf.winters.visited / ha; }
        live.guests += (left * tf.winters.visited - live.guests) / 7.0;
        live.turf = (live.turf + (1.0 - live.turf) * r.heals).min(1.0);
        return;
    }

    let year = DAYS as f32;
    let (mut grass, mut corn, mut at_the_door) = (0.0f32, 0.0f32, 0.0f32);
    for h in live.herds.iter().filter(|h| h.kind != NONE) {
        let k = &lay.herds[h.kind as usize];
        let eats = k.eats_with(tf.rears.get(h.kind as usize).copied().unwrap_or(k.reared));
        let feed = h.heads * eats * (1.0 - k.grass) / year;
        grass += h.heads * eats * k.grass / year;
        corn += feed;
        if k.shed { at_the_door += feed; }
    }
    // Pigs and hens first eat what falls off the farm. Only the rest comes from the barn.
    let falls = r.scraps * (g[PLOUGH] + 0.3 * g[WOOD]);
    let scraps = at_the_door.min(falls / year);
    corn -= scraps;
    let eaten = if ha > 0.0 { grass.min(ha * live.sward * r.bite * open) } else { 0.0 };
    let left = (left - eaten).max(0.0);
    let guests = left * tf.winters.visited;
    if ha > 0.0 { live.sward -= (eaten + guests) / ha; }
    let walked = (grass - eaten) * tf.winters.finds;
    sum.lacked += grass - eaten;
    // What walking saves of the hay shows in the months in which nothing grows.
    if grows < r.stops * r.grass {
        sum.winter[0] += grass - eaten;
        sum.winter[1] += walked;
    }
    sum.spare += left;
    live.guests += (guests - live.guests) / 7.0;
    live.away += (if grass > 0.0 { walked / grass } else { 0.0 } - live.away) / 7.0;
    // What the walking has not found comes out of the barn.
    let eaten = eaten + walked;
    sum.hay += grass - eaten;
    sum.corn += corn;
    // Bitten to the ground the turf goes, and it is slow to come back.
    if ha > 0.0 && live.sward < r.worn {
        live.turf = (live.turf - r.heals * 2.0 * (1.0 - live.sward / r.worn)).max(0.05);
    } else {
        live.turf = (live.turf + (1.0 - live.turf) * r.heals).min(1.0);
    }
    let whole = grass + corn + scraps;
    let fed = if whole > 0.0 { (eaten + scraps + (grass - eaten) * tf.fed[0] + corn * tf.fed[1]) / whole } else { 1.0 };

    let mut dung = 0.0;
    for h in live.herds.iter_mut().filter(|h| h.kind != NONE) {
        let k = &lay.herds[h.kind as usize];
        let kind = h.kind as usize;
        let rears = tf.rears.get(kind).copied().unwrap_or(k.reared);
        let all_born = h.heads * k.born * r.lives * fed * fed / year;
        let born = all_born * rears;
        sum.calves[kind] += all_born - born;
        let old = h.heads / k.life / year;
        let lost = h.heads * (0.85 - fed).max(0.0) * r.starves;
        // Nobody lets a pig starve in its sty: what cannot be fed there is killed for its meat.
        let (lost, unfed) = if k.shed { (0.0, lost) } else { (lost, 0.0) };
        // While corn costs more than such a beast brings, only as many are wanted as it pays
        // for (`week::what_beasts_bear`). The tract's own day decides about the rest.
        let pays = tf.pays.get(kind).copied().unwrap_or(1.0);
        // And of those that live on hay as many as the barn will carry to the next grass.
        let pays = if k.shed { pays } else { pays.min(tf.winters.carries) };
        let want = if !k.shed && pays < 1.0 { h.want * pays } else if pays < 1.0 { (h.want * pays).max(h.want.min(falls / (k.eats * (1.0 - k.grass)).max(1e-3))) } else { h.want };
        let lacks = (want - h.heads).max(0.0);
        let keep = (born - old).min(lacks / 45.0).max(0.0);
        let bought = lacks * tf.restock.get(kind).copied().unwrap_or(0.0);
        // A farmer who wants fewer lets them go over some months and not on one day, and
        // over some weeks where they eat more than they are worth.
        let spare = (h.heads - want).max(0.0) / if pays < 1.0 { r.killed_off } else { 120.0 };
        let off = old + (born - old - keep).max(0.0) + spare + unfed;
        h.heads = (h.heads + born - lost - off.min(h.heads + born) + bought).max(0.0);
        sum.heads[kind] += h.heads;
        sum.off[kind] += off;
        sum.short[kind] += lacks;
        sum.placed[kind] += bought;
        dung += h.heads * k.dung / year * r.kept;
        if h.want <= 0.0 && h.heads < 0.05 { *h = Beasts::default(); }
    }
    let fields = tilled(g);
    if fields > 0.5 {
        for j in 0..3 { soil.food[j] += dung * r.dung[j] / fields; }
    } else {
        sum.dung += dung;
    }
}
