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
use crate::afield::{heavy, reaps_a_day, sown_by};
use crate::given::*;
use crate::held;
use crate::lay::*;
use crate::plot::*;
use crate::season;
use crate::sky;
use crate::soil::{self, SoilRules};
use crate::tools::*;
use crate::town::TownFarm;
use base::*;
use board::Look;
use rayon::prelude::*;

const CHUNK: usize = 1024;

/// What the tracts of one town needed and brought in today: the great farm's part of them, and
/// the families'.
#[derive(Clone, Debug, Default)]
pub struct TownDay {
    pub town: u32,
    pub sides: [Side; 2],
}

/// One of the two.
#[derive(Clone, Debug, Default)]
pub struct Side {
    /// Hand hours wanted for each job, and those of them on ground level enough for machines.
    pub need: [f32; JOBS],
    pub level: [f32; JOBS],
    /// Dry tonnes wanted from the barn, in place of grass and as corn; and of that corn what pigs and hens want beyond what they find at the door.
    pub hay: f32,
    pub corn: f32,
    pub door: f32,
    /// Dung from tracts that have no field to put it on.
    pub dung: f32,
    /// Tonnes reaped, by crop, and tonnes that stand ripe tonight.
    pub reaped: Vec<f32>,
    pub ripe: Vec<f32>,
    /// By herd: grown beasts, those parted with today, those still wanted, those put to a
    /// new flock today.
    pub heads: Vec<f32>,
    pub off: Vec<f32>,
    /// Of those that grew up, what is for sale and not for the neighbours; and those that have lived out their years.
    pub sale: Vec<f32>,
    pub aged: Vec<f32>,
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
    /// By crop: tonnes of seed that went into the ground today, and tonnes that the fields still want
    /// which are to be sown before that crop is reaped again. Hectares sown today, and all that are
    /// ever sown.
    pub seed: Vec<f32>,
    pub sows: Vec<f32>,
    pub sown_ha: f32,
    pub sown_all: f32,
    /// By crop, of what turned ripe today: hectares, and those times the tonnes that stand on one, that its soil would bear
    /// in a usual year on clean ground, and what coming again, weeds and the sky have left of that ([`crate::account`]).
    pub turned: Vec<[f32; 6]>,
}

impl TownDay {
    fn of(town: u32, lay: &Lay) -> Self {
        let herds = || vec![0.0; lay.herds.len()];
        let crops = || vec![0.0; lay.crops.len()];
        let side = || Side { reaped: crops(), ripe: crops(), heads: herds(), off: herds(), sale: herds(), aged: herds(), short: herds(), placed: herds(), calves: herds(), seed: crops(), sows: crops(), ..Side::default() };
        Self { town, sides: [side(), side()] }
    }
    /// `own` is the families' part of it, in hours of a great farm; `more` how many it takes them.
    fn work(&mut self, job: usize, hours: f32, level: f32, own: f32, more: f32) {
        self.sides[0].work(job, hours * (1.0 - own), level);
        self.sides[1].work(job, hours * own * more, level);
    }
    /// So much of something, a part of it the families'.
    fn part(&mut self, own: f32, n: f32, of: impl Fn(&mut Side) -> &mut f32) {
        *of(&mut self.sides[0]) += n * (1.0 - own);
        *of(&mut self.sides[1]) += n * own;
    }
}

impl Side {
    fn add(&mut self, o: &Side) {
        let sum = |a: &mut [f32], b: &[f32]| a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        sum(&mut self.need, &o.need);
        sum(&mut self.level, &o.level);
        sum(&mut self.reaped, &o.reaped);
        sum(&mut self.ripe, &o.ripe);
        sum(&mut self.heads, &o.heads);
        sum(&mut self.off, &o.off);
        sum(&mut self.sale, &o.sale);
        sum(&mut self.aged, &o.aged);
        sum(&mut self.short, &o.short);
        sum(&mut self.placed, &o.placed);
        sum(&mut self.calves, &o.calves);
        sum(&mut self.harvest, &o.harvest);
        sum(&mut self.seed, &o.seed);
        sum(&mut self.sows, &o.sows);
        if self.turned.len() < o.turned.len() { self.turned.resize(o.turned.len(), [0.0; 6]); }
        for (a, b) in self.turned.iter_mut().zip(&o.turned) { a.iter_mut().zip(b).for_each(|(a, b)| *a += b); }
        self.sown_ha += o.sown_ha;
        self.sown_all += o.sown_all;
        self.lacked += o.lacked;
        for k in 0..2 { self.winter[k] += o.winter[k]; }
        self.spare += o.spare;
        self.hay += o.hay;
        self.corn += o.corn;
        self.door += o.door;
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
    ahead: i32,
    reap_days: f32,
    sheds: f32,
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
    keeps: crate::digs::Keeps,
    melts: f32,
    more: f32,
    fallow: f32,
}

impl Rules {
    fn read(look: &Look) -> Self {
        let g = |x: &Given| look.given(x) as f32;
        Self {
            soil: SoilRules::of(look.givens),
            sow_days: look.given(&SOW_DAYS) as i32,
            ahead: look.given(&OPENS_AHEAD) as i32,
            reap_days: g(&REAP_DAYS),
            sheds: g(&SHEDS),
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
            keeps: crate::digs::Keeps::of(look.givens),
            melts: g(&SNOW_MELTS),
            more: 1.0 + g(&SMALL_HOURS),
            fallow: g(&FALLOW_HOURS),
        }
    }
}

/// What stands on a slot, in tonnes a hectare, if the rest of its season is usual.
///
/// Gives also what a usual year would have made of it.
#[allow(clippy::too_many_arguments)]
pub fn stands_for(rules: &SoilRules, lay: &Lay, day: Day, tract: usize, works: [f64; 3], soil: &Soil, s: &Slot, tf: &TownFarm, share: f32) -> (f64, f64) {
    let c = s.crop as usize;
    let crop = &lay.crops[c];
    let b = soil::bears(rules, lay, tract, works, soil, c, tf.yields.get(c).copied().unwrap_or(1.0) as f64);
    let sky = served(lay, day, tract, works[1], s).map_or(1.0, |x| x.sky);
    let tended = 1.0 - rules.weeds * (1.0 - s.minded() as f64);
    let again = if crop.cover == PLOUGH { 1.0 - rules.again * share as f64 } else { 1.0 };
    let usual = b.tonnes * again * s.bears as f64;
    (usual * sky * tended, usual)
}

/// How the season has served so far what stands on a slot. None for a field that is not sown.
pub fn served(lay: &Lay, day: Day, tract: usize, watered: f64, s: &Slot) -> Option<season::Served> {
    if matches!(s.stage, Stage::Bare | Stage::Sowing) { return None; }
    let reaped = season::reaping(day, s);
    // When it is ripe its season is over.
    let known = if reaped <= day.month_count() as i64 { reaped as f64 + 1.0 } else { season::known(day) };
    Some(season::served(lay, tract, s.crop as usize, reaped, known, watered))
}

pub(crate) fn day(f: &mut Fields, look: &Look) -> Vec<TownDay> {
    let rules = Rules::read(look);
    let sky = sky::Today::of(look.day);
    let Fields { farms, town_of, ground, soils, slots, lives, woods, towns, lay, .. } = f;
    let (farms, town_of, ground, towns, lay) = (&*farms, &*town_of, &*ground, &*towns, &*lay);

    let on_common: Vec<f32> = towns.iter().map(|tf| held::on_common(look, tf)).collect();
    let on_common = &on_common;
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
                let (rain, warm) = sky.over(&lay.sky, p);
                let now = Today { rain, c: sky.of_month(&lay.warmth[i]) + warm, mm: sky.of_month(&lay.rain[i]) * rain, day: look.day };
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
                let both = Both::of(tf, farms[i].own, g, on_common[t as usize]);
                rests(&rules, p, g, tf, &mut soils[n], now.rain);
                crops(&rules, lay, i, &farms[i], g, &both, &mut soils[n], &mut slots[n], &now, sum);
                beasts(&rules, lay, p, g, &both, &mut soils[n], &slots[n], live, &now, sum);
            }
            sums
        })
        .collect();

    let mut whole: Vec<TownDay> = (0..towns.len()).map(|t| TownDay::of(t as u32, lay)).collect();
    for sum in parts.iter().flatten() {
        for (all, some) in whole[sum.town as usize].sides.iter_mut().zip(&sum.sides) { all.add(some); }
    }
    whole
}

/// The two who farm a tract between them, the great farm and its families, and how much of each
/// job gets done there today with the hands of both.
struct Both<'a> {
    tf: &'a TownFarm,
    /// The families' part of the fields, and of the beasts.
    own: f32,
    cows: f32,
    got: [f32; JOBS],
    fed: [f32; 3],
}

impl<'a> Both<'a> {
    fn of(tf: &'a TownFarm, own: f32, g: &Ground, common: f32) -> Self {
        let cows = held::part_of_beasts(own, g, common);
        let mut got = tf.got;
        for (a, b) in got.iter_mut().zip(&tf.small.got) { *a += (b - *a) * own; }
        let mut fed = tf.fed;
        for (a, b) in fed.iter_mut().zip(&tf.small.fed) { *a += (b - *a) * cows; }
        Both { tf, own, cows, got, fed }
    }
}

/// The weather over one tract today.
#[derive(Clone, Copy)]
struct Today {
    /// Rain beside the usual, warmth, and rain at a month's pace.
    rain: f32,
    c: f32,
    mm: f32,
    day: Day,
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

/// What the ground gives back, and what the rain washes out: nitrogen by as much as falls, so that a
/// field that rests has gained more after a dry autumn than after a wet one.
fn rests(r: &Rules, p: &Place, g: &Ground, tf: &TownFarm, soil: &mut Soil, rain: f32) {
    let ha = tilled(g) as f64;
    let year = DAYS as f64;
    let good = 0.35 + 1.1 * p.good as f64;
    for j in 0..3 {
        let mut back = r.soil.back[j] * good * tf.back as f64;
        // Clover comes into an old meadow by itself.
        if j == 0 && ha > 0.0 { back += r.grass_fixes * g[MEADOW] as f64 / ha; }
        let pool = soil.food[j] as f64;
        let falls = if j == 0 { rain as f64 } else { 1.0 };
        soil.food[j] = (pool + (back - pool * r.soil.lost[j] * falls) / year).max(0.0) as f32;
    }
    soil::frees(&r.soil, soil, 1.0 / year);
    if p.limy { soil.sweet = 1.0; } else { soil.sweet = (soil.sweet - soil.sweet / (r.sours * DAYS as f32)).max(0.0); }
}

#[allow(clippy::too_many_arguments)]
fn crops(r: &Rules, lay: &Lay, i: usize, farm: &Farm, g: &Ground, both: &Both, soil: &mut Soil, slots: &mut [Slot; SLOTS], now: &Today, sum: &mut TownDay) {
    let p = &lay.place[i];
    let tf = both.tf;
    let mut used: f32 = slots[..FIELDS_KEPT].iter().map(Slot::takes).sum();
    let ha_fed = tilled(g).max(0.1);
    let today = now.day.of_year();
    // Ditches silt up and fens fill, whatever grows there.
    let [spade, lifts] = r.keeps.hours(farm, p.low);
    if spade > 0.0 { sum.work(OTHER, spade / DAYS as f32, 1.0, both.own, r.more); }
    if lifts > 0.0 { sum.work(WATERING, lifts / DAYS as f32, 1.0, both.own, r.more); }
    let (mut corn, mut cleans) = (0.0f32, 0.0f32);
    // What has been opened ahead for one crop does not lie free for another.
    let opened: f32 = slots[..FIELDS_KEPT].iter().filter(|s| s.stage != Stage::Sowing).flat_map(|s| s.opened).sum();
    for n in 0..SLOTS {
        let s = &mut slots[n];
        if s.is_free() { continue; }
        let c = s.crop as usize;
        let crop = &lay.crops[c];
        let yearly = n < FIELDS_KEPT;
        // Coppice stands in the great farm's woods.
        let own = if n == COPPICE { 0.0 } else { s.families(yearly, both.own) };
        if yearly {
            sum.part(both.own, s.ha, |x| &mut x.sown_all);
            // By what is meant for the year, and less where it was not sown.
            let ha = if matches!(s.stage, Stage::Growing | Stage::Ripe) { s.stands } else { s.ha };
            if crop.rests { cleans += ha; } else { corn += ha; }
            // The ground for the next sowing is opened in the months before it, a little each day, where nothing stands on it and it is not frozen. Winter corn is opened for
            // while the last of it still stands on other ground: as long as that had to be in first, all of it was ploughed in the weeks of sowing.
            let waits = if s.stage == Stage::Sowing { 0 } else { s.opens_in(today, r.sow_days) };
            if waits > 0 && waits <= r.ahead && now.c > 0.0 && crop.hours[PLOUGHING] > 0.0 {
                let ha = s.meant(farm, g).min(g[PLOUGH] - used - (opened - s.opened[0] - s.opened[1])).max(0.0);
                for (n, (part, more)) in [(1.0 - both.own, 1.0), (both.own, r.more)].into_iter().enumerate() {
                    let pace = (ha * part - s.opened[n]).max(0.0) / waits as f32;
                    sum.sides[n].work(PLOUGHING, crop.hours[PLOUGHING] * pace * more, p.level);
                    s.opened[n] += pace * [&tf.got, &tf.small.got][n][PLOUGHING];
                }
            }
        }
        match s.stage {
            Stage::Bare => {
                let waits = s.opens_in(today, r.sow_days);
                if waits > 0 {
                    // It wants seed if it comes to be sown before there is new corn.
                    if (s.sow as i32 - today).rem_euclid(DAYS) < (s.reap as i32 - today).rem_euclid(DAYS) { sum.part(own, s.ha.max(0.0) * crop.seed.1, |x| &mut x.sows[c]); }
                    continue;
                }
                let ha = s.ha.min(g[PLOUGH] - used);
                if ha <= 0.01 { continue; }
                used += ha;
                *s = Slot { stage: Stage::Sowing, todo: ha, stands: 0.0, sky: 1.0, theirs: own, care: s.minded(), days: 1, bears: 1.0, gives: 0.0, ..*s };
                sum.part(own, ha * crop.seed.1, |x| &mut x.sows[c]);
            }
            Stage::Sowing => {
                // Until it stands it is thought to be hoed as the last was.
                s.care += s.minded();
                s.days += 1;
                // A quarter quicker than it has to be, so that a wet week can be made up.
                // Each as far as its hands and its seed reach.
                let own = both.own;
                let mut done = sown_by(s, tf, r.sow_days as f32, own);
                // What was opened ahead only wants its seed.
                let open = s.to_open(done);
                for (n, more) in [1.0, r.more].into_iter().enumerate() {
                    sum.sides[n].work(PLOUGHING, crop.hours[PLOUGHING] * open[n] * more, p.level);
                    sum.sides[n].work(SOWING, crop.hours[SOWING] * done[n] * more, p.level);
                }
                let ploughs = crop.hours[PLOUGHING] > 0.0;
                for (n, got) in [&tf.got, &tf.small.got].into_iter().enumerate() {
                    let ready = (done[n] - open[n]) * got[SOWING];
                    s.opened[n] -= ready;
                    done[n] = ready + open[n] * if ploughs { got[PLOUGHING].min(got[SOWING]) } else { got[SOWING] };
                    sum.sides[n].seed[c] += done[n] * crop.seed.1;
                    sum.sides[n].sown_ha += done[n];
                }
                let [ours, theirs] = done;
                let done = ours + theirs;
                s.theirs = if s.stands + done > 0.0 { (s.theirs * s.stands + theirs) / (s.stands + done) } else { own };
                s.todo -= done;
                s.stands += done;
                sum.part(own, s.todo.max(0.0) * crop.seed.1, |x| &mut x.sows[c]);
                if s.todo <= 0.01 || s.days as i32 > r.sow_days {
                    // What was not sown in its weeks is not sown this year. They count from the day on which the ground was begun: rye follows the last rye of a tract within a
                    // month, and as long as they ended on a day of the year a fifth of it was never sown, and after a slow harvest nothing.
                    s.todo = 0.0;
                    s.opened = [0.0; 2];
                    (s.care, s.days) = (0.0, 0);
                    s.stage = if s.stands > 0.01 { Stage::Growing } else { Stage::Bare };
                }
            }
            Stage::Growing => {
                s.days = s.days.saturating_add(1);
                if !yearly && s.bears < 1.0 { s.bears = (s.bears + 1.0 / (crop.waits.max(0.5) * DAYS as f32)).min(1.0); }
                let long = days_between(s.sow, s.reap) as f32;
                let upkeep = if yearly { 0.0 } else { (crop.hours[PLOUGHING] + crop.hours[SOWING]) / DAYS as f32 };
                let (weed, water) = (crop.hours[WEEDING] / long + upkeep, crop.hours[WATERING] / long);
                sum.work(WEEDING, weed * s.stands, p.level, own, r.more);
                sum.work(WATERING, water * s.stands, p.level, own, r.more);
                s.care += if weed + water > 0.0 { (weed * both.got[WEEDING] + water * both.got[WATERING]) / (weed + water) } else { 1.0 };
                let since = (today - s.reap as i32).rem_euclid(DAYS);
                if since < 45 && s.days >= 30 {
                    let share = if yearly { s.stands / g[PLOUGH].max(0.1) } else { 0.0 };
                    let works = farm.works(tilled(g));
                    let (tonnes, _) = stands_for(&r.soil, lay, now.day, i, works, soil, s, tf, share);
                    s.gives = tonnes as f32;
                    s.sky = served(lay, now.day, i, works[1], s).map_or(1.0, |x| x.sky) as f32;
                    s.todo = s.stands;
                    s.stage = Stage::Ripe;
                    if yearly {
                        let tended = 1.0 - r.soil.weeds * (1.0 - s.minded() as f64);
                        let again = if crop.cover == PLOUGH { 1.0 - r.soil.again * share as f64 } else { 1.0 };
                        let soil = tonnes / (f64::from(s.sky) * tended * again * f64::from(s.bears)).max(1e-6);
                        let row = &mut sum.sides[0].turned;
                        if row.len() <= c { row.resize(c + 1, [0.0; 6]); }
                        for (a, x) in row[c].iter_mut().zip([1.0, tonnes, soil, again, tended, f64::from(s.sky)]) { *a += (x * f64::from(s.stands)) as f32; }
                    }
                }
            }
            Stage::Ripe => {
                let since = (today - s.reap as i32).rem_euclid(DAYS);
                let pace = reaps_a_day(s, r.reap_days);
                // A thin crop is sooner cut, and asks for fewer hands.
                let heavy = heavy(s, crop);
                let mut got = [1.0f32; 2];
                for job in [REAPING, LIFTING, PICKING, HAYING] {
                    if crop.hours[job] <= 0.0 { continue; }
                    sum.work(job, crop.hours[job] * heavy * pace, p.level, own, r.more);
                    got = [got[0].min(tf.got[job]), got[1].min(tf.small.got[job])];
                }
                // Each reaps its own, and has what it reaped.
                let [ours, own] = [got[0] * (1.0 - own), got[1] * own];
                let done = pace * (ours + own);
                let own = if ours + own > 0.0 { own / (ours + own) } else { 0.0 };
                let tonnes = done * s.gives;
                s.todo -= done;
                for j in 0..3 {
                    // Only what was sown on fed ground is taken from it; a wood feeds itself.
                    if n != COPPICE { soil.food[j] = (soil.food[j] - tonnes * crop.npk[j] / ha_fed).max(0.0); }
                }
                // What is sown each year has its seed taken out of the barn. A plantation is made good
                // out of what it bears.
                let seed = if yearly { 0.0 } else { done * crop.seed_of_main() };
                sum.part(own, (tonnes - seed).max(0.0), |x| &mut x.reaped[c]);
                let price = tf.prices.get(crop.gives[0].0 as usize).copied().unwrap_or(0.0);
                sum.part(own, tonnes * price, |x| &mut x.harvest[0]);
                sum.part(own, tonnes / s.sky.max(0.05) * price, |x| &mut x.harvest[1]);
                // Every day it stands it sheds, and in a wet week it sprouts and rots. In the mean of all
                // months the square of the rain is as much more than 1 as rain strays.
                s.gives *= 1.0 - r.sheds * (0.4 + 0.6 * now.rain * now.rain / (1.0 + p.swing * p.swing));
                if s.todo <= 0.01 || since > 75 {
                    s.todo = 0.0;
                    s.days = if yearly { s.days } else { 0 };
                    s.stage = if yearly { Stage::Bare } else { Stage::Growing };
                    if yearly {
                        s.stands = 0.0;
                    } else {
                        // A rich year that somebody has given by hand is over with its harvest.
                        (s.care, s.bears) = (0.0, s.bears.min(1.0));
                        s.stands = s.ha;
                    }
                }
            }
        }
        // What stands ready is as good as in the rick to whoever reckons how long it must last.
        if s.stage == Stage::Ripe { sum.part(own, s.todo * s.gives, |x| &mut x.ripe[c]); }
    }
    if g[PLOUGH] < 0.1 { return; }
    // What lies at rest is ploughed again and again while weeds grow, so that they do not seed.
    let bare = (g[PLOUGH] - corn - cleans).max(0.0);
    if now.c >= STIRS_C && bare > 0.05 {
        let days = (p.warm_months * rate::MONTH as f32).max(60.0);
        sum.work(PLOUGHING, r.fallow * bare / days, p.level, both.own, r.more);
        soil.stirred += (both.got[PLOUGHING] - soil.stirred) / days;
    }
    let share = |ha: f32| (ha / g[PLOUGH]) as f64;
    soil::weeds(&r.soil, tf.rest as f64, soil, share(cleans), share(corn + cleans), 1.0 / DAYS as f64);
}
/// Weeds grow, and so does most of what is sown, in months as warm as this. `Place::warm_months`
/// counts them.
pub const STIRS_C: f32 = 10.0;

/// A beast that gets less than this part of what it would eat grows thin and may die.
pub const THIN: f32 = 0.85;

#[allow(clippy::too_many_arguments)]
fn beasts(r: &Rules, lay: &Lay, p: &Place, g: &Ground, both: &Both, soil: &mut Soil, slots: &[Slot; SLOTS], live: &mut Live, now: &Today, sum: &mut TownDay) {
    let (tf, cows) = (both.tf, both.cows);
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
        sum.sides[0].spare += left;
        if ha > 0.0 { live.sward -= left * tf.winters.visited / ha; }
        live.guests += (left * tf.winters.visited - live.guests) / 7.0;
        live.turf = (live.turf + (1.0 - live.turf) * r.heals).min(1.0);
        return;
    }

    let year = DAYS as f32;
    let feeds = |kind: u16| tf.feeds.get(kind as usize).copied().unwrap_or(1.0);
    let (mut grass, mut corn, mut at_the_door) = (0.0f32, 0.0f32, 0.0f32);
    for h in live.herds.iter().filter(|h| h.kind != NONE) {
        let k = &lay.herds[h.kind as usize];
        let eats = k.eats_with(tf.rears.get(h.kind as usize).copied().unwrap_or(k.reared));
        // No corn for those that are not worth it ([`crate::feed::without_corn`]).
        let feed = h.heads * eats * (1.0 - k.grass) / year * if k.shed { 1.0 } else { feeds(h.kind) };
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
    // Whose they are is one for this: all of a town let each other onto their grass.
    let walks = &mut sum.sides[0];
    walks.lacked += grass - eaten;
    // What walking saves of the hay shows in the months in which nothing grows.
    if grows < r.stops * r.grass {
        walks.winter[0] += grass - eaten;
        walks.winter[1] += walked;
    }
    walks.spare += left;
    live.guests += (guests - live.guests) / 7.0;
    live.away += (if grass > 0.0 { walked / grass } else { 0.0 } - live.away) / 7.0;
    // What the walking has not found comes out of the barn.
    let eaten = eaten + walked;
    sum.part(cows, grass - eaten, |x| &mut x.hay);
    sum.part(cows, corn, |x| &mut x.corn);
    sum.part(cows, at_the_door - scraps, |x| &mut x.door);
    // Bitten to the ground the turf goes, and it is slow to come back.
    if ha > 0.0 && live.sward < r.worn {
        live.turf = (live.turf - r.heals * 2.0 * (1.0 - live.sward / r.worn)).max(0.05);
    } else {
        live.turf = (live.turf + (1.0 - live.turf) * r.heals).min(1.0);
    }
    // How well each kind is fed. A mare gets nothing of what the hens find at the door.
    let part = |of: f32, all: f32| if all > 0.0 { (of / all).min(1.0) } else { 1.0 };
    let (on_grass, at_door) = (part(eaten + (grass - eaten) * both.fed[0], grass), part(scraps + (at_the_door - scraps) * both.fed[2], at_the_door));

    let mut dung = 0.0;
    for h in live.herds.iter_mut().filter(|h| h.kind != NONE) {
        let k = &lay.herds[h.kind as usize];
        let kind = h.kind as usize;
        let rears = tf.rears.get(kind).copied().unwrap_or(k.reared);
        // Those that are killed in their first weeks are of this year; those that are grown today were born when the herd was as it stood
        // some years ago.
        let fed = k.grass * on_grass + (1.0 - k.grass) * if k.shed { at_door } else { both.fed[1] * feeds(h.kind) };
        let one = k.born * r.lives * fed * fed / year;
        let born = h.bred[2] * one * rears;
        sum.part(cows, h.heads * one * (1.0 - rears), |x| &mut x.calves[kind]);
        let mut before = h.heads;
        for third in &mut h.bred { before = std::mem::replace(third, *third + (before - *third) * 3.0 / (k.grows * year)); }
        let old = h.heads / k.life / year;
        let lost = h.heads * (THIN - fed).max(0.0) * r.starves;
        // Nobody lets a pig starve in its sty: what cannot be fed there is killed for its meat.
        let (lost, unfed) = if k.shed { (0.0, lost) } else { (lost, 0.0) };
        // While corn costs more than such a beast brings, only as many are wanted as it pays
        // for (`week::what_beasts_bear`). The tract's own day decides about the rest.
        let pays = tf.pays.get(kind).copied().unwrap_or(1.0);
        // And of those that live on hay as many as the barn will carry to the next grass.
        let pays = if k.shed { pays } else { pays.min(tf.winters.carries) };
        let want = if !k.shed && pays < 1.0 { h.want * pays } else if pays < 1.0 { (h.want * pays).max(h.want.min(falls / (k.eats * (1.0 - k.grass)).max(1e-3))) } else { h.want };
        let lacks = (want - h.heads).max(0.0);
        // Of the young that are not needed in the place of the old ones some are for sale, though there were grass for them here or next door. What
        // the farmers would like to have beside them is no measure for that: they had grass for ten times as many horses, so of forty foals a year not one was sold.
        let sells = tf.breed.get(kind).map_or(0.0, |b| b.sells);
        let young = (born - old).max(0.0);
        let sale = young * sells;
        // The others he keeps while he has grass for more.
        let keep = (young - sale).min(lacks / 45.0);
        let restock = |of: &[f32]| of.get(kind).copied().unwrap_or(0.0);
        let [ours, theirs] = [restock(&tf.restock) * (1.0 - cows), restock(&tf.small.restock) * cows];
        let bought = lacks * (ours + theirs);
        // A farmer who wants fewer lets them go over some months and not on one day, and
        // over some weeks where they eat more than they are worth.
        let spare = (h.heads - want).max(0.0) / if pays < 1.0 { r.killed_off } else { 120.0 };
        // Those that have lived out their years go to the butcher ([`crate::breed::past_it`]) and never to another flock. Among the young ones in the pens nobody could tell them apart, and
        // an old cow began a whole life anew: wherever there was grass for more, herds grew by all that were born and nothing was ever slaughtered of age.
        let off = young - sale - keep + spare + unfed;
        h.heads = (h.heads + born - lost - (off + sale + old).min(h.heads + born) + bought).max(0.0);
        sum.part(cows, sale, |x| &mut x.sale[kind]);
        sum.part(cows, old, |x| &mut x.aged[kind]);
        sum.part(cows, h.heads, |x| &mut x.heads[kind]);
        sum.part(cows, off, |x| &mut x.off[kind]);
        sum.part(cows, lacks, |x| &mut x.short[kind]);
        (sum.sides[0].placed[kind], sum.sides[1].placed[kind]) = (sum.sides[0].placed[kind] + lacks * ours, sum.sides[1].placed[kind] + lacks * theirs);
        dung += h.heads * k.dung / year * r.kept;
        if h.want <= 0.0 && h.heads < 0.05 { *h = Beasts::default(); }
    }
    let fields = tilled(g);
    if fields > 0.5 {
        soil::dungs(&r.soil, soil, r.dung.map(|kg| (dung * kg / fields) as f64));
    } else {
        sum.sides[0].dung += dung;
    }
}
