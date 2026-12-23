//! The order of the work: ten ages on a coarse net, then the finished land on a fine one.
//!
//! In each age the plates move first and rivers and ice work on what they have left. The
//! land that was thickened does not stand there at once, it rises through the whole age
//! while the rivers cut it. When the last age is over everything is laid over onto a net
//! with sixteen times as many points, the rivers cut the small valleys, the last ice
//! comes and goes, and soil and ore are looked for.
//!
//! **Going back.** A planet keeps which settings it was made with from which age on
//! ([`Asked`]) and nothing of the bench it was made on. To run on from an age, the ages
//! before it are gone through again. They come out as they did, because everything here
//! always comes out as it did, and the player sees their planet's past run by once more.
//! That takes some of a minute and saves a hundred megabytes in every planet.

use crate::crust::plates::NONE;
use crate::crust::{AGE_MY, Crust, height_above_which, old_net};
use crate::net::arrow::times;
use crate::net::carry::{Carry, leans};
use crate::net::grain::Grain;
use crate::net::{LOT, strew};
use crate::strata::stands::Stands;
use crate::strata::{Before, By, Past, Rocks, column};
use crate::work::{Marks, Work};
use crate::{Age, Glimpse, Group, Here, Net, Planet, Settings, Skin, Watch, Water};
use crate::{beds, ice, knobs, rivers, sky, soil, strata, wear};
use base::*;
use facts::Catalogue;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

base::givens! { pub(crate) GIVENS:
    /// How much colder than its age a cold spell was, in an age as warm as today.
    SPELLS_COLDER_C = 6.0, "°C", Unchecked, "Tierney and others 2020";
    /// How far the warmth of the ages swings to both sides of its mean, and where that mean lies above today's. Most of the past was warmer than now.
    AGES_SWING_C = 4.5, "°C", Unchecked, "Scotese and others 2021, drawn in for the shorter memory of ten ages";
    AGES_WARMER_C = 2.0, "°C", Unchecked, "Scotese and others 2021";
    /// More rain for each degree.
    WARM_IS_WET = 0.025, "share a °C", Unchecked, "Held and Soden 2006";
    /// How much higher the sea stands for each degree that an age is warmer, by water that was ice and by the swelling of the sea.
    WARM_RISES = 12.0, "m a °C", Unchecked, "65 m lie on the land as ice today and are gone five degrees from here; warm water swells by about a metre a degree";
    /// Land that stood out of the sea when its water was measured out, beside what the setting asks for today. Through most of the past more of the lands lay under water than now.
    PAST_LAND = 0.85, "share", Unchecked, "Ronov 1994, Algeo and Seslavinsky 1995: a fifth to a half of the continents were drowned, three tenths are today";
    /// How late in the last age the sea fell to where it is now: 1 is evenly, more is later.
    FELL_LATE = 2.0, "power", Unchecked, "Miller and others 2005: 50 to 100 m higher until the first ice lay on Antarctica 34 million years ago, as high as that again before";
    /// More water presses the floor of the sea down, so against the land it rises by this much of what it would.
    FLOOR_YIELDS = 0.76, "share", WorkedOut, "1 / (1 + 1.03 / 3.3)";
    /// How long rivers work on the fine net, which gives them their small valleys.
    FINISH_MY = 6.0, "million years", Chosen, "long enough for streams to cut and too short to move the coasts";
}

/// Stretches in an age, after each of which the crust floats up again.
pub(crate) const STRETCHES: usize = 3;
/// Steps of the rivers in each.
const RIVER_STEPS: usize = 4;
/// Stretches on the fine net, after each of which deeper rock may lie open.
const FINE_STRETCHES: usize = 2;
const FINE_STEPS: usize = 4;
/// Share of the whole work done when the ages are over, as a clock would tell it.
const AGES_SHARE: f32 = 0.4;

/// Which settings were asked for from which age on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Asked { pub from_age: u32, pub settings: Settings }

pub(crate) fn make(settings: &Settings, here: &Here, all: &Catalogue, watch: &dyn Watch) -> Planet {
    let asked = vec![Asked { from_age: 0, settings: knobs::sound(settings) }];
    run(asked, None, here, all, watch)
}

pub(crate) fn remake(old: &Planet, after_age: usize, settings: &Settings, all: &Catalogue, watch: &dyn Watch) -> Planet {
    let new = knobs::sound(settings);
    let Some(first) = old.asked.first() else {
        // A planet nobody made has no past to go back to.
        return make(settings, &old.here, all, watch);
    };
    // The ball stays as large as it is, whatever happens on it.
    let new = Settings { radius_km: first.settings.radius_km, ..new };
    let now = &old.settings;
    let whole = old.ages.len() == now.ages as usize && old.net.len() != old.old_net.len();
    if whole && !knobs::differ(now, &new, Group::Crust) && !knobs::differ(now, &new, Group::Water) {
        // Only what lies in the ground was changed: the land is as it was.
        let mut planet = Planet { settings: new.clone(), from: Some(old.name.clone()), name: String::new(), ..old.clone() };
        if let Some(last) = planet.asked.last_mut() { last.settings = new; }
        watch.stage(Said::new("planet.stage.ores"), 0.5);
        planet.beds = beds::lay(&planet, all);
        watch.stage(Said::new("planet.stage.done"), 1.0);
        return planet;
    }
    let from_age = (after_age + 1).min(old.ages.len()) as u32;
    let mut asked: Vec<Asked> = old.asked.iter().filter(|a| a.from_age < from_age).cloned().collect();
    asked.push(Asked { from_age, settings: new });
    run(asked, Some(old.name.clone()), &old.here, all, watch)
}

/// Everything that stands on the bench while the ages run.
struct Bench<'a> {
    asked: Vec<Asked>,
    /// How many ages there will be.
    total: usize,
    rocks: Rocks,
    crust: Crust,
    past: Past,
    ages: Vec<Age>,
    named: bool,
    old: Arc<Net>,
    water: Option<Measured>,
    watch: &'a dyn Watch,
}

/// The water of the sea, as it was measured out: in metres on a square kilometre, the
/// height it stood at then, and the share of land that was asked for.
#[derive(Clone, Copy)]
struct Measured { land: f64, level: f64, much: f64 }

/// The wish that was in force in an age.
fn in_force(asked: &[Asked], age: usize) -> &Asked {
    let i = asked.iter().rposition(|a| a.from_age as usize <= age).unwrap_or(0);
    &asked[i]
}

impl Asked {
    /// How many ages the planet was to have. An age that was to be the last is gone
    /// through as the last, even where another wish has since put more behind it.
    fn total(&self) -> usize { (self.settings.ages as usize).max(self.from_age as usize).max(1) }
}

fn run(asked: Vec<Asked>, from: Option<String>, here: &Here, all: &Catalogue, watch: &dyn Watch) -> Planet {
    let first = asked[0].settings.clone();
    let last = asked[asked.len() - 1].clone();
    let total = last.total();
    let chance = Chance::new(first.seed);
    watch.stage(Said::new("planet.stage.first_land"), 0.0);

    let net = old_net(first.radius_km, first.spacing_km, chance);
    let rocks = Rocks::find(all);
    let mut work = empty(first, chance, net);
    let crust = Crust::begin(&mut work);
    work.sea_m = sea_for(&work.net, &work.height, work.settings.land);
    strata::begin(&mut work, &rocks);
    look(watch, &work);

    let old = work.net.clone();
    let mut bench = Bench { asked, total, rocks, crust, past: Past::default(), ages: Vec::new(), named: false, old, water: None, watch };
    for age in 0..total {
        bench.age(&mut work, age);
        if watch.stop() { break; }
    }
    if !bench.named { bench.crust.name_lands(&work); }
    if !watch.stop() {
        if let Some(planet) = bench.finish(&work, &last.settings, from.clone(), here, all) { return planet; }
    }
    // Stopped: the planet is closed as it stands, on the net of the ages. It has soil,
    // rivers and ore like any other, only drawn with a broader pen, and can be run on
    // from where it was left.
    watch.stage(Said::new("planet.stage.stopped"), 0.95);
    let mut stands = Stands::itself(&work);
    let sea = work.sea_m;
    wear::open_gorges(&mut work);
    level_to_sea(&mut work, &mut stands, sea);
    sky::weather(&mut work);
    bench.close(work, stands, None, &last.settings, from, here, all)
}

fn empty(settings: Settings, chance: Chance, net: Arc<Net>) -> Work {
    let n = net.len();
    Work {
        settings,
        chance,
        net,
        age: 0,
        height: vec![0.0; n],
        sea_m: 0.0,
        gorge_m: vec![0.0; n],
        rises: vec![0.0; n],
        crust_km: Vec::new(),
        land_crust: Vec::new(),
        crust_age: Vec::new(),
        plate: Vec::new(),
        rock: Vec::new(),
        wears: Vec::new(),
        sinks: Vec::new(),
        loose_m: vec![0.0; n],
        ice_m: vec![0.0; n],
        iced: vec![0.0; n],
        warmth: Vec::new(),
        rain: Vec::new(),
        down: Vec::new(),
        flow: vec![0.0; n],
        order: Vec::new(),
        water: vec![Water::Dry; n],
        lakes: Table::new(),
        marks: vec![Marks::default(); n],
        layers: Vec::new(),
    }
}

/// The height of the sea that leaves this share of the ball dry.
fn sea_for(net: &Net, height: &[f64], land: f64) -> f64 { height_above_which(net, height, land.clamp(0.02, 0.98)) }

/// The water that fills a ball of these heights up to a level, in metres on a square
/// kilometre.
fn water_below(net: &Net, height: &[f64], sea_m: f64) -> f64 {
    (0..net.len()).map(|p| (sea_m - height[p]).max(0.0) * net.area_km2[p] as f64).sum()
}

/// The height at which so much water comes to stand.
fn sea_of_water(net: &Net, height: &[f64], water: f64) -> f64 {
    let mut order: Vec<u32> = (0..height.len() as u32).collect();
    order.par_sort_unstable_by(|a, b| height[*a as usize].total_cmp(&height[*b as usize]).then(a.cmp(b)));
    let (mut level, mut km2, mut left) = (f64::MIN, 0.0, water);
    for p in order {
        let (floor, area) = (height[p as usize], net.area_km2[p as usize] as f64);
        if km2 > 0.0 {
            let takes = (floor - level) * km2;
            if takes >= left { return level + left / km2; }
            left -= takes;
        }
        level = floor;
        km2 += area;
    }
    if km2 > 0.0 { level + left / km2 } else { 0.0 }
}

/// Counts all heights from the sea of today.
fn level_to_sea(work: &mut Work, stands: &mut Stands, sea_m: f64) {
    work.height.par_iter_mut().with_min_len(LOT).for_each(|h| *h -= sea_m);
    stands.sink(sea_m);
    work.sea_m = 0.0;
}

fn look(watch: &dyn Watch, work: &Work) {
    watch.look(Arc::new(Glimpse {
        net: work.net.clone(),
        height: work.height.iter().map(|h| *h as f32).collect(),
        plate: work.plate.clone(),
        ice: work.ice_m.iter().map(|i| *i > 10.0).collect(),
        flow: work.flow.iter().map(|f| *f as f32).collect(),
        sea_m: work.sea_m as f32,
    }));
}

/// The sky of an age: today's, warmer or colder, and most so near the poles.
fn weather(work: &mut Work, warmer_c: f64) {
    sky::weather(work);
    let net = work.net.clone();
    let wetter = (1.0 + WARM_IS_WET.value * warmer_c).max(0.3) as f32;
    work.warmth.par_iter_mut().zip(work.rain.par_iter_mut()).enumerate().with_min_len(LOT).for_each(|(p, (warmth, rain))| {
        let lat = maths::asin(net.arrow(p)[2]).to_degrees();
        let more = (warmer_c * sky::by_pole(lat)) as f32;
        for m in 0..12 {
            warmth[m] += more;
            rain[m] *= wetter;
        }
    });
}

impl Bench<'_> {
    fn say(&self, key: &'static str, age: usize, share: f32) {
        let said = Said::new(key)
            .with(Arg::Number((age + 1) as f64, Unit::Count))
            .with(Arg::Number(self.total as f64, Unit::Count));
        self.watch.stage(said, share);
    }

    /// How much warmer than today an age was. The warmth of the ball rises and falls
    /// slowly, over several ages, and never twice alike. The last age ends today and is
    /// close to it.
    fn warmer(&self, work: &Work, age: usize, is_last: bool) -> f64 {
        let first = Chance::new(self.asked[0].settings.seed).why("warmth of the ages");
        let round = first.why("round").between(4.5, 7.5);
        let turn = first.why("turn").unit();
        let own = work.chance.why("warmth of the ages").nth(age as i64).bell();
        let c = AGES_WARMER_C.value + AGES_SWING_C.value * maths::sin(maths::TAU * (age as f64 / round + turn)) + 1.2 * own;
        if is_last { c * 0.4 } else { c }
    }

    /// One age, from the plates to the last layer of mud.
    fn age(&mut self, work: &mut Work, age: usize) {
        let settings = in_force(&self.asked, age).settings.clone();
        let is_last = age + 1 >= in_force(&self.asked, age).total();
        // A new number from here on is a new future with the same past.
        let chance = Chance::new(settings.seed);
        if settings.seed != work.settings.seed { self.crust.aims_from(chance); }
        work.settings = settings;
        work.chance = chance;
        work.age = age;
        let each = AGES_SHARE / self.total as f32;
        let begun = age as f32 * each;

        self.say("planet.stage.plates", age, begun);
        strata::harden(work, &self.rocks);
        let (net, watch, sea_m, flow) = (work.net.clone(), self.watch, work.sea_m as f32, vec![0.0f32; work.net.len()]);
        let ice = vec![false; work.net.len()];
        let deeds = self.crust.slide(work, &mut |scene| {
            watch.look(Arc::new(Glimpse {
                net: net.clone(),
                height: scene.height,
                plate: scene.plate,
                ice: ice.clone(),
                flow: flow.clone(),
                sea_m,
            }));
        });
        strata::build(work, &mut self.past, &deeds, &self.rocks);

        // Rain and rivers, while the land rises.
        self.say("planet.stage.rivers", age, begun + 0.4 * each);
        let warmer = self.warmer(work, age, is_last);
        let stretch = AGE_MY.value / STRETCHES as f64;
        // The sea goes to where this age leaves it as slowly as plates and warmth do.
        let (sea_was, mut sea_will) = (work.sea_m, work.sea_m);
        for i in 0..STRETCHES {
            let left = AGE_MY.value - i as f64 * stretch;
            let will = self.crust.rises(work, left, stretch);
            if i == 0 {
                let land = work.settings.land.min(0.97);
                let asked = sea_for(&work.net, &will, land);
                if self.water.is_none_or(|w| w.land != land) {
                    let level = sea_for(&work.net, &will, land * PAST_LAND.value);
                    self.water = Some(Measured { land, level, much: water_below(&work.net, &will, level) });
                }
                let stands = self.water.map_or(asked, |w| {
                    let fills = sea_of_water(&work.net, &will, w.much);
                    w.level + (fills - w.level) * FLOOR_YIELDS.value + WARM_RISES.value * warmer
                });
                sea_will = if is_last { asked } else { stands };
            }
            let gone = (i + 1) as f64 / STRETCHES as f64;
            // It stood high until some thirty million years ago and has fallen since.
            let gone = if is_last { maths::pow(gone, FELL_LATE.value) } else { gone };
            work.sea_m = if age == 0 { sea_will } else { maths::lerp(sea_was, sea_will, gone) };
            // Ranges make their own rain, so the sky is asked again when they stand.
            if i != 1 { weather(work, warmer); }
            strata::seas(work, wear::sea_stands(stretch), stretch, &self.rocks);
            let before = Before::of(work);
            let (net, land, crust) = (work.net.clone(), work.land_crust.clone(), &self.crust);
            wear::run(work, stretch, RIVER_STEPS, &|gained| crust.floats_up(&net, &land, gained), &|| false);
            strata::wear_off(work, &mut self.past, &mut self.crust, &before, By::Rivers, &self.rocks);
            self.crust.risen();
            look(self.watch, work);
        }

        // The cold spells of the age, if it had any.
        let colder = work.settings.ice_ages * SPELLS_COLDER_C.value - 1.5 * warmer.max(-2.0);
        if work.settings.ice_ages > 0.0 && colder > 1.0 {
            self.say("planet.stage.ice", age, begun + 0.85 * each);
            let before = Before::of(work);
            ice::round(work, colder);
            strata::wear_off(work, &mut self.past, &mut self.crust, &before, By::Ice, &self.rocks);
            look(self.watch, work);
        } else {
            work.ice_m = vec![0.0; work.net.len()];
            work.iced.iter_mut().for_each(|i| *i *= 0.5);
        }

        strata::mark(work, &self.crust);
        strata::lay(work, &mut self.past, &self.crust, &self.rocks);
        // What lives on the lands of today parted from its kin some two hundred million
        // years ago.
        if !self.named && age + 4 >= self.total {
            self.crust.name_lands(work);
            self.named = true;
        }
        self.write_age(work, age, warmer, deeds.said, deeds.from.iter().filter(|q| **q == NONE).count());
    }

    fn write_age(&mut self, work: &Work, age: usize, warmer: f64, mut said: Vec<Said>, newborn: usize) {
        let net = &work.net;
        let share = |counts: &dyn Fn(usize) -> bool, of: &dyn Fn(usize) -> bool| {
            let (mut some, mut all) = (0.0, 0.0);
            for p in 0..net.len() {
                if of(p) {
                    all += net.area_km2[p] as f64;
                    if counts(p) { some += net.area_km2[p] as f64; }
                }
            }
            if all > 0.0 { some / all } else { 0.0 }
        };
        let dry = |p: usize| work.height[p] >= work.sea_m;
        if share(&|p| work.ice_m[p] > 10.0, &dry) > 0.10 { said.push(Said::new("planet.happens.ice")); }
        if share(&|p| work.marks[p].has(Marks::SWAMP), &dry) > 0.07 { said.push(Said::new("planet.happens.swamps")); }
        if share(&|p| work.marks[p].has(Marks::DESERT), &dry) > 0.30 { said.push(Said::new("planet.happens.deserts")); }
        if share(&|p| !dry(p), &|p| work.land_crust[p]) > 0.40 { said.push(Said::new("planet.happens.drowned")); }
        if share(&|p| work.marks[p].has(Marks::SHUT_IN_SEA | Marks::SALT_LAKE), &|_| true) > 0.05 { said.push(Said::new("planet.happens.shut_seas")); }
        if newborn as f64 > 0.20 * net.len() as f64 { said.push(Said::new("planet.happens.new_floor")); }
        if said.is_empty() { said.push(Said::new("planet.happens.quiet")); }
        self.ages.push(Age {
            million_years_ago: ((self.total - 1 - age) as f64 * AGE_MY.value) as f32,
            sea_m: work.sea_m as f32,
            warmer_c: warmer as f32,
            height: work.height.iter().map(|h| *h as f32).collect(),
            plate: work.plate.clone(),
            rock: work.rock.clone(),
            ice: work.ice_m.iter().map(|i| *i > 10.0).collect(),
            swamp: work.marks.iter().map(|m| m.has(Marks::SWAMP)).collect(),
            flow: work.flow.iter().map(|f| *f as f32).collect(),
            said,
        });
    }

    /// Lays the land over onto the fine net and finishes it there. Nothing if the player
    /// has pressed stop on the way: half a finish is no planet.
    fn finish(&mut self, coarse: &Work, settings: &Settings, from: Option<String>, here: &Here, all: &Catalogue) -> Option<Planet> {
        let watch = self.watch;
        let stop = || watch.stop();
        watch.stage(Said::new("planet.stage.fine_net"), AGES_SHARE);
        let spacing = fine_spacing(settings);
        let first = Chance::new(self.asked[0].settings.seed);
        let fine = Arc::new(strew(settings.radius_km, spacing, first.why("fine net")));
        let carry = Carry::between(&coarse.net, &fine);

        let mut work = empty(settings.clone(), Chance::new(settings.seed), fine.clone());
        work.age = self.total;
        work.height = self.roughened(coarse, &fine, &carry);
        work.loose_m = carry.plain(&coarse.loose_m);
        work.iced = carry.plain(&coarse.iced.iter().map(|i| *i as f64 * 0.5).collect::<Vec<f64>>()).iter().map(|i| *i as f32).collect();
        work.plate = carry.near.iter().map(|q| coarse.plate[*q as usize]).collect();
        work.rises = carry.blend(&coarse.net, &fine, &self.crust.rises_on(coarse, FINISH_MY.value));
        let mut stands = Stands::on(coarse, &fine, &carry, &self.crust.fold);
        // Some coasts will rise a little more and others sink: the share of land is asked of
        // the land as it will be.
        let will: Vec<f64> = work.height.iter().zip(&work.rises).map(|(h, r)| h + r * FINISH_MY.value).collect();
        let sea = sea_for(&fine, &will, settings.land);
        drop(will);
        level_to_sea(&mut work, &mut stands, sea);
        stands.lay_bare(&mut work, &coarse.layers, &self.rocks);
        look(watch, &work);
        if stop() { return None; }

        watch.stage(Said::new("planet.stage.valleys"), AGES_SHARE + 0.10);
        sky::weather(&mut work);
        let nothing = vec![0.0; coarse.net.len()];
        for i in 0..FINE_STRETCHES {
            let years = FINISH_MY.value / FINE_STRETCHES as f64;
            let floats = |gained: &[f64]| {
                let much = carry.mean(&fine, gained, &nothing);
                carry.plain(&self.crust.floats_up(&coarse.net, &coarse.land_crust, &much))
            };
            let floated = wear::run(&mut work, years, FINE_STEPS, &floats, &stop);
            if stop() { return None; }
            let rises = std::mem::take(&mut work.rises);
            stands.rise(&rises, years);
            stands.rise(&floated, 1.0);
            work.rises = rises;
            stands.lay_bare(&mut work, &coarse.layers, &self.rocks);
            look(watch, &work);
            watch.stage(Said::new("planet.stage.valleys"), AGES_SHARE + 0.10 + 0.13 * (i + 1) as f32);
        }

        wear::open_gorges(&mut work);
        stands.lay_bare(&mut work, &coarse.layers, &self.rocks);
        watch.stage(Said::new("planet.stage.last_ice"), AGES_SHARE + 0.38);
        ice::last_spells(&mut work);
        stands.lay_bare(&mut work, &coarse.layers, &self.rocks);
        look(watch, &work);
        if stop() { return None; }
        // The land is another than when the sky was last asked: valleys, and a coast full
        // of inlets.
        sky::weather(&mut work);
        work.layers = coarse.layers.clone();
        drop(fine);
        Some(self.close(work, stands, Some(carry.near), settings, from, here, all))
    }

    /// The coarse heights on the fine net, with hills in between where the land is steep
    /// and hard, and hardly any where rivers have laid it level.
    fn roughened(&self, coarse: &Work, fine: &Net, carry: &Carry) -> Vec<f64> {
        let radius = coarse.settings.radius_km;
        let wide = 1.5 * coarse.net.spacing_km(radius);
        // Metres a kilometre that the ground rises there.
        let steep: Vec<f64> = leans(&coarse.net, &coarse.height).iter().map(|l| crate::net::arrow::long(l.up) / radius).collect();
        let hilly: Vec<f64> = (0..coarse.net.len())
            .map(|p| {
                // Hard rock keeps its hills. Ground laid down by water has none.
                let hard = 1.0 / (0.55 + 0.6 * coarse.wears[p]).min(2.5);
                let laid = maths::ease(4.0, 24.0, coarse.loose_m[p]);
                let sea = if coarse.height[p] < coarse.sea_m - 30.0 { 0.4 } else { 1.0 };
                // How steep the land is says already how hard it is.
                (0.28 * steep[p].min(400.0) * wide + 14.0 * hard) * (1.0 - 0.85 * laid) * sea + 3.0
            })
            .collect();
        let hilly = carry.plain(&hilly);
        let mut height = carry.blend(&coarse.net, fine, &coarse.height);
        let grain = Grain::new(coarse.chance.why("hills"));
        height.par_iter_mut().enumerate().with_min_len(LOT).for_each(|(p, h)| {
            *h += hilly[p] * grain.heap(times(fine.arrow(p), radius / wide), 3, 0.55);
        });
        carry.agree(&coarse.net, fine, &mut height, &coarse.height, 2);
        height
    }

    /// Today's water, soil and ore, and everything into its place. `near` tells which
    /// point of the ages' net each point belongs to; none where they are the same.
    #[allow(clippy::too_many_arguments)]
    fn close(&mut self, mut work: Work, stands: Stands, near: Option<Vec<u32>>, settings: &Settings, from: Option<String>, here: &Here, all: &Catalogue) -> Planet {
        let watch = self.watch;
        watch.stage(Said::new("planet.stage.water"), 0.84);
        let today = rivers::today(&mut work);
        watch.stage(Said::new("planet.stage.soil"), 0.91);
        let soils = soil::finish(&work, all);
        look(watch, &work);

        // The columns end where the finished ground begins.
        let mut layers = std::mem::take(&mut work.layers);
        let worn = stands.worn(&work, layers.len());
        layers.par_iter_mut().zip(&worn).with_min_len(256).for_each(|(c, m)| column::wear_off(c, *m));

        let n = work.net.len();
        let whole = |v: f32| v.round().clamp(-127.0, 127.0) as i8;
        let old_land = (0..n).map(|p| self.crust.old_land[near.as_ref().map_or(p, |q| q[p] as usize)]).collect();
        let skin = Skin {
            height: work.height.iter().map(|h| (h - work.sea_m) as f32).collect(),
            rock: soils.top,
            cover_m: soils.cover_m,
            soil: soils.soil,
            warmth: work.warmth.par_iter().with_min_len(LOT).map(|w| w.map(whole)).collect(),
            rain: work.rain.par_iter().with_min_len(LOT).map(|r| r.map(|mm| (mm / 4.0).round().clamp(0.0, 255.0) as u8)).collect(),
            flow: today.flow,
            high_water: today.high_water,
            down: std::mem::take(&mut work.down),
            water: std::mem::take(&mut work.water),
            wet: soils.wet,
            iced: std::mem::take(&mut work.iced),
            old_land,
        };
        // Whoever watches may still be looking at the last glimpse of the net.
        let net = std::mem::take(&mut work.net);
        let mut planet = Planet {
            name: String::new(),
            from,
            settings: settings.clone(),
            here: here.clone(),
            net: Arc::try_unwrap(net).unwrap_or_else(|shared| (*shared).clone()),
            skin,
            lakes: today.lakes,
            beds: Table::new(),
            old_net: (*self.old).clone(),
            ages: std::mem::take(&mut self.ages),
            layers,
            asked: self.asked.clone(),
            past: std::mem::take(&mut self.past),
        };
        watch.stage(Said::new("planet.stage.ores"), 0.95);
        planet.beds = beds::lay(&planet, all);
        watch.stage(Said::new("planet.stage.done"), 1.0);
        planet
    }
}

/// Kilometres between the points of the finished net. A large planet asked for in the
/// finest detail would not fit in an ordinary computer, so there are never more points
/// than some eight million.
fn fine_spacing(s: &Settings) -> f64 {
    let ball = 4.0 * maths::PI * s.radius_km * s.radius_km;
    let points = limit::hold("planet.points", ball / (0.866 * s.spacing_km * s.spacing_km), 1000.0, 8_000_000.0);
    (ball / (0.866 * points)).sqrt()
}
