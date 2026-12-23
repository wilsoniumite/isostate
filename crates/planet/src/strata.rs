//! What was laid where: the layers under every point, and what kind of place it was in
//! each age.
//!
//! Rock is laid by what a place was. A swamp leaves coal, a warm shallow sea limestone,
//! a desert red sandstone, a sea shut in under a dry sky salt, and mud becomes shale.
//! Fire pushes granite up from below and spreads lava on top. A range folds and bakes
//! what it is made of, and rivers take it off again from above and lay the deep rock
//! bare. The kinds of place are kept as marks, one set for each age, carried along with
//! the plates: `beds` finds every ore from them.

pub(crate) mod column;
pub(crate) mod stands;

use crate::crust::plates::NONE;
use crate::crust::{Crust, Deeds, follow, looks_west};
use crate::net::LOT;
use crate::net::arrow::times;
use crate::net::grain::Grain;
use crate::net::spread::patches;
use crate::place::far_km;
use crate::wear::INLAND_SEA_KM2;
use crate::wear::flood::sea_of;
use crate::work::{Marks, Work};
use crate::Water;
use base::*;
use facts::Catalogue;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

base::givens! { pub(crate) GIVENS:
    /// Mud and sand stay loose at the top; below that they are pressed to rock.
    STAYS_LOOSE = 25.0, "m", Chosen, "ground that a spade can move";
    PRESSED = 0.85, "share", Unchecked, "mud loses more, sand less";
    /// How fast shells and reefs build in the warmest, clearest water while there is room for them. Old shelves hold a few metres for each million years because their floors sank no faster, and not because the reefs were slow.
    REEFS_BUILD = 30.0, "m a million years", Unchecked, "Schlager 2000; the Bahamas laid five kilometres in 160 million years";
    /// The same for the small drifting shells that make chalk, further out.
    CHALK_FALLS = 20.0, "m a million years", Unchecked, "the chalk of England and Denmark, 400 to 1,000 m in 35 million years";
    /// And far out over the ocean's own floor, where little lives and no mud comes.
    OOZE_FALLS = 3.0, "m a million years", Unchecked, "cores of the deep sea, 1 to 10 before they are pressed";
    /// Deeper than this no light reaches the reefs, and deeper than the next shells dissolve before they come to rest.
    REEFS_DROWN_M = 150.0, "m", Unchecked, "Schlager 1981";
    LIME_MELTS_M = 4000.0, "m", Unchecked, "the depth below which the ocean's floor is bare of lime, 3,500 to 5,000 m";
    /// How much higher the floor of a sea comes to lie for each metre laid on it: it sinks under the load.
    FLOOR_KEEPS = 0.4, "share", WorkedOut, "(3.3 - 2.4) / (3.3 - 1.03), as the shore reckons it";
    /// Metres of salt that an age leaves in a sea shut in under a dry sky.
    SALT_LEFT = 260.0, "m an age", Unchecked, "Zechstein, Michigan and the Mediterranean hold 200 to 2,000";
    /// How high above a rising sea the ground water of a low coast stands at the surface.
    DAMMED_M = 12.0, "m", Chosen, "the coal swamps of Pennsylvania and the Ruhr stood within some metres of a sea that came back again and again; a coastal plain rises half a metre in a kilometre";
    /// What a swamp behind a rising shore leaves: the seam, and the mud of its floods between and over the peat.
    PEAT_LEAVES = 12.0, "m a rise of the sea", Unchecked, "one round of coal, mud and sand of the Pennsylvanian, 10 to 20 m";
    /// Water passes over less than this and is a swamp: metres in a metre.
    SWAMP_SLOPE = 0.0035, "rise over run", Unchecked, "coastal plains and the feet of ranges";
    /// Rain beside what the sun could take back: above this much ground stays wet, below that it is desert.
    WET_ABOVE = 1.05, "ratio", Unchecked, "Budyko";
    DESERT_BELOW = 0.28, "ratio", Unchecked, "UNEP's dryness index puts deserts below 0.2";
}

/// The rocks that ages lay down and change, found once by the names the design gives them.
/// Loose ground has kinds of its own, which `soil` names when everything has come to rest.
pub(crate) struct Rocks {
    pub granite: RockId,
    pub basalt: RockId,
    pub gneiss: RockId,
    pub schist: RockId,
    pub slate: RockId,
    pub quartzite: RockId,
    pub marble: RockId,
    pub sandstone: RockId,
    pub red_sandstone: RockId,
    pub shale: RockId,
    pub limestone: RockId,
    pub chalk: RockId,
    pub salt: RockId,
    pub ophiolite: RockId,
    wears: Vec<f64>,
    /// Share of the water that goes underground: in limestone and its kin it finds its own
    /// way through the rock and leaves the ground above without a stream.
    sinks: Vec<f32>,
}

impl Rocks {
    pub fn find(all: &Catalogue) -> Rocks {
        let id = |name: &str| {
            let found = all.rocks.iter().find(|(_, r)| r.name == name || r.key == key_of(name));
            found.map_or(RockId(0), |(id, _)| id)
        };
        Rocks {
            granite: id("granite"),
            basalt: id("basalt"),
            gneiss: id("gneiss"),
            schist: id("schist"),
            slate: id("slate"),
            quartzite: id("quartzite"),
            marble: id("marble"),
            sandstone: id("sandstone"),
            red_sandstone: id("red_sandstone"),
            shale: id("shale"),
            limestone: id("limestone"),
            chalk: id("chalk"),
            salt: id("salt_rock"),
            ophiolite: id("ophiolite"),
            sinks: {
                let lime = [id("limestone"), id("chalk"), id("marble")];
                all.rocks.iter().map(|(i, r)| if lime.contains(&i) { r.leaks as f32 } else { 0.0 }).collect()
            },
            wears: all.rocks.rows().iter().map(|r| if r.wears > 0.0 { r.wears } else { 1.0 }).collect(),
        }
    }

    pub fn wears(&self, rock: RockId) -> f64 { self.wears.get(rock.index()).copied().unwrap_or(1.0) }
    pub fn sinks(&self, rock: RockId) -> f32 { self.sinks.get(rock.index()).copied().unwrap_or(0.0) }

    /// What a rock is at a depth, counted as if the ground had its usual warmth, and the
    /// depth at which it turns into something else again.
    pub(crate) fn baked(&self, rock: RockId, deep_m: f32) -> (RockId, f32) {
        let steps: [(f32, RockId); 3] = if rock == self.shale || rock == self.slate || rock == self.schist {
            [(4000.0, self.slate), (6500.0, self.schist), (10_500.0, self.gneiss)]
        } else if rock == self.limestone || rock == self.chalk {
            [(5000.0, self.marble), (f32::INFINITY, self.marble), (f32::INFINITY, self.marble)]
        } else if rock == self.sandstone || rock == self.red_sandstone {
            [(5000.0, self.quartzite), (f32::INFINITY, self.quartzite), (f32::INFINITY, self.quartzite)]
        } else if rock == self.basalt {
            [(7000.0, self.schist), (12_000.0, self.gneiss), (f32::INFINITY, self.gneiss)]
        } else if rock == self.granite {
            [(12_500.0, self.gneiss), (f32::INFINITY, self.gneiss), (f32::INFINITY, self.gneiss)]
        } else {
            [(f32::INFINITY, rock); 3]
        };
        let mut now = rock;
        for (below, becomes) in steps {
            if deep_m < below { return (now, below); }
            // Schist does not turn back into slate.
            if !(rock == self.schist && becomes == self.slate) { now = becomes; }
        }
        (now, f32::INFINITY)
    }
}

/// What the ages did to each point of the coarse net, kept with the planet so that its
/// ores can be laid again under other settings.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Past {
    /// For each age, what kind of place every point was; carried with the plates to where
    /// the point is today.
    pub marks: Vec<Vec<u32>>,
    /// For each age, metres of solid rock taken off.
    pub cut: Vec<Vec<f32>>,
    /// How hard the rock was ever folded.
    pub fold: Vec<f32>,
}

impl Past {
    pub fn was(&self, age: usize, p: usize, mark: u32) -> bool {
        self.marks.get(age).and_then(|m| m.get(p)).is_some_and(|m| Marks(*m).has(mark))
    }
    /// Metres taken off since the end of an age.
    pub fn cut_since(&self, age: usize, p: usize) -> f32 {
        self.cut.iter().skip(age + 1).map(|c| c.get(p).copied().unwrap_or(0.0)).sum()
    }
}

/// The first layers: the oldest land is gneiss and granite with stripes of old sea floor,
/// and over half of it lies what earlier seas and rivers left. Without that soft cover the
/// first ages would have no plains, since hard rock alone makes none.
pub(crate) fn begin(work: &mut Work, rocks: &Rocks) {
    let grain = Grain::new(work.chance.why("oldest rock"));
    let (net, radius) = (work.net.clone(), work.settings.radius_km);
    work.layers = (0..net.len())
        .into_par_iter()
        .with_min_len(LOT)
        .map(|p| {
            if !work.land_crust[p] { return column::plain(rocks.basalt, 0); }
            let at = times(net.arrow(p), radius / 60.0);
            let mut c = column::plain(if grain.heap(at, 4, 0.55) > 0.15 { rocks.granite } else { rocks.gneiss }, 0);
            // Narrow belts of old lava and mud between the granites.
            if grain.other(1).crests(times(at, 0.7), 3, 0.5) > 0.72 {
                column::lay_on(&mut c, rocks.schist, 3500.0, 0);
            } else if grain.other(2).heap(at, 3, 0.5) > 0.7 {
                column::lay_on(&mut c, rocks.quartzite, 900.0, 0);
            }
            let cover = 850.0 * grain.other(3).heap(times(at, 0.45), 4, 0.5) as f32;
            if cover > 0.0 {
                let kind = grain.other(4).heap(times(at, 0.9), 3, 0.5);
                column::lay_on(&mut c, rocks.sandstone, cover * 0.35, 0);
                column::lay_on(&mut c, if kind > 0.3 { rocks.limestone } else { rocks.shale }, cover, 0);
            }
            c
        })
        .collect();
    lay_bare(work, rocks);
}

/// Everything goes where its plate went, and then the plates' own work is written down:
/// lava, molten rock below, folding and baking.
pub(crate) fn build(work: &mut Work, past: &mut Past, deeds: &Deeds, rocks: &Rocks) {
    let age = work.age as u8;
    let old = std::mem::take(&mut work.layers);
    work.layers = follow(&deeds.from, &old, Vec::new());
    drop(old);
    for m in past.marks.iter_mut() { *m = follow(&deeds.from, m, 0); }
    for c in past.cut.iter_mut() { *c = follow(&deeds.from, c, 0.0); }

    let grain = Grain::new(work.chance.why("molten rock").nth(work.age as i64));
    let (net, radius, land) = (work.net.clone(), work.settings.radius_km, &work.land_crust);
    work.layers.par_iter_mut().enumerate().with_min_len(256).for_each(|(p, c)| {
        if deeds.from[p] == NONE || c.is_empty() {
            *c = column::plain(if land[p] { rocks.gneiss } else { rocks.basalt }, age);
        }
        let d = &deeds.at[p];
        let at = times(net.arrow(p), radius);
        // Molten rock rises in separate bodies some ten to twenty kilometres across.
        let body = grain.heap(times(at, 1.0 / 26.0), 3, 0.5);
        let patch = grain.other(1).heap(times(at, 1.0 / 14.0), 3, 0.55);
        if d.fold > 0.05 {
            column::heap_up(c, 1.0 + 0.6 * d.fold.min(1.2));
            column::bake(c, 4200.0 * d.fold.min(1.5), rocks);
        }
        if d.met > 0.3 && body > 0.05 {
            let roof = 2600.0 - 1100.0 * body.min(1.0) as f32;
            column::push_in(c, rocks.granite, roof, roof + 5200.0 * d.met.min(1.3), age);
        }
        if d.arc > 0.12 {
            if body > -0.15 {
                let roof = 2100.0 - 900.0 * body.clamp(0.0, 1.0) as f32;
                column::push_in(c, rocks.granite, roof, roof + 5500.0 * d.arc.min(1.4), age);
            }
            column::lay_on(c, rocks.basalt, 1100.0 * d.arc.min(1.5) * (0.55 + 0.5 * patch as f32).max(0.0), age);
        }
        if d.rift > 4.0 {
            // Dark melt that never came up lies under a rift; some of it did.
            if body > 0.35 { column::push_in(c, rocks.basalt, 1700.0, 1700.0 + 45.0 * d.rift, age); }
            if patch > 0.0 { column::lay_on(c, rocks.basalt, 160.0 * patch as f32, age); }
        }
        if d.scraped > 0.3 && land[p] && patch > 0.1 {
            column::lay_on(c, rocks.ophiolite, 900.0 * d.scraped.min(1.5) * patch as f32, age);
        }
        if deeds.lava[p] > 20.0 {
            if body > 0.2 { column::push_in(c, rocks.basalt, 1500.0, 1500.0 + deeds.lava[p], age); }
            column::lay_on(c, rocks.basalt, deeds.lava[p], age);
        }
    });
    lay_bare(work, rocks);
}

/// The rock rivers find at the surface, and how it wears: the first layer.
pub(crate) fn lay_bare(work: &mut Work, rocks: &Rocks) {
    work.rock = work.layers.par_iter().with_min_len(LOT).map(|c| c.first().map_or(RockId(0), |l| l.rock)).collect();
    work.wears = work.rock.par_iter().with_min_len(LOT).map(|r| rocks.wears(*r)).collect();
    work.sinks = work.rock.par_iter().with_min_len(LOT).map(|r| rocks.sinks(*r)).collect();
}

/// How things stood before rivers or ice were let loose.
pub(crate) struct Before { height: Vec<f64>, loose_m: Vec<f64>, crust_km: Vec<f64> }

/// Who has been at work since: the land rises under rivers and stands still under ice, so
/// what went is found in different ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By { Rivers, Ice }

impl Before {
    pub fn of(work: &Work) -> Before {
        Before { height: work.height.clone(), loose_m: work.loose_m.clone(), crust_km: work.crust_km.clone() }
    }
    /// Metres of ground gained or lost at a point, loose and solid together. Rivers write
    /// it down in the thickness of the crust.
    fn gained(&self, work: &Work, by: By, p: usize) -> f64 {
        match by {
            By::Rivers => (work.crust_km[p] - self.crust_km[p]) * 1000.0,
            By::Ice => work.height[p] - self.height[p],
        }
    }
}

/// Takes off the layers what rivers or ice took off the land.
pub(crate) fn wear_off(work: &mut Work, past: &mut Past, crust: &mut Crust, before: &Before, by: By, rocks: &Rocks) {
    let n = work.net.len();
    if past.cut.len() <= work.age { past.cut.resize(work.age + 1, vec![0.0; n]); }
    let gained: Vec<f64> = (0..n).into_par_iter().with_min_len(LOT).map(|p| before.gained(work, by, p)).collect();
    // What the loose ground did not lose or gain was solid rock.
    let gone: Vec<f32> = (0..n).map(|p| (work.loose_m[p] - before.loose_m[p] - gained[p]).max(0.0) as f32).collect();
    work.layers.par_iter_mut().zip(&gone).with_min_len(256).for_each(|(c, g)| column::wear_off(c, *g));
    for p in 0..n {
        past.cut[work.age][p] += gone[p];
        if by == By::Ice { work.crust_km[p] = before.crust_km[p] + gained[p] / 1000.0; }
        crust.held(work, p, gained[p]);
    }
    lay_bare(work, rocks);
}

/// The sky at a point over a whole year.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Year {
    pub mean_c: f64,
    /// Rain beside what the sun could take back.
    pub wet: f64,
}

impl Year {
    pub fn of(warmth: &[f32; 12], rain: &[f32; 12]) -> Year {
        let mean_c = warmth.iter().map(|c| *c as f64).sum::<f64>() / 12.0;
        let rain_mm = rain.iter().map(|r| *r as f64).sum::<f64>();
        // The sun's thirst after Turc, as the rivers reckon it.
        let c = mean_c.max(-10.0);
        let thirst = (300.0 + 25.0 * c + 0.05 * c * c * c).max(50.0);
        Year { mean_c, wet: rain_mm / thirst }
    }
}

/// Rise over run from a point down to where its water goes.
pub(crate) fn slope(work: &Work, p: usize) -> f64 {
    let q = work.down.get(p).map_or(p, |q| *q as usize);
    if q == p { return 0.0; }
    let far_m = crate::net::arrow::far(work.net.arrow(p), work.net.arrow(q)) * work.settings.radius_km * 1000.0;
    ((work.height[p] - work.height[q]) / far_m.max(1.0)).max(0.0)
}

/// Says of every point what kind of place it was in this age. The plates have left their
/// marks already, and the rivers theirs of deltas and salt lakes.
pub(crate) fn mark(work: &mut Work, crust: &Crust) {
    let net = work.net.clone();
    let n = net.len();
    let radius = work.settings.radius_km;
    let sea: Vec<bool> = (0..n).map(|p| work.water[p] == Water::Sea).collect();
    // How much of the wide surroundings is land.
    let land = crust.surroundings(&net, &sea.iter().map(|s| if *s { 0.0 } else { 1.0 }).collect::<Vec<f64>>());
    // Basins deeper than a sill that do not hang together with the widest one.
    let (basin, areas) = patches(&net, |p| sea[p] && work.height[p] < work.sea_m - 25.0);
    let widest = (0..areas.len()).max_by(|a, b| areas[*a].total_cmp(&areas[*b]).then(b.cmp(a)));
    let grain = Grain::new(work.chance.why("first seas"));

    let marks: Vec<Marks> = (0..n)
        .into_par_iter()
        .with_min_len(1024)
        .map(|p| {
            let mut m = work.marks[p];
            let y = Year::of(&work.warmth[p], &work.rain[p]);
            let above = work.height[p] - work.sea_m;
            let lat = maths::asin(net.arrow(p)[2]).to_degrees().abs();
            if sea[p] {
                let deep = -above;
                if deep < 200.0 { m.set(Marks::SHALLOW_SEA); }
                let shut = basin[p] != u32::MAX && Some(basin[p] as usize) != widest;
                if shut || land[p] > 0.60 { m.set(Marks::SHUT_IN_SEA); }
                if deep < 70.0 && y.mean_c > 20.0 && work.loose_m[p] < 40.0 { m.set(Marks::REEF); }
                // Trade winds push the water off a west coast, and cold water full of
                // food comes up in its place.
                if deep < 350.0 && land[p] > 0.12 && (8.0..38.0).contains(&lat) && looks_west(&net, radius, p, 55.0, |q| sea[q]) {
                    m.set(Marks::UPWELLING);
                }
                if work.age == 0 && work.land_crust[p] { m.set(Marks::FIRST_SEA); }
            } else {
                let flat = slope(work, p);
                let sinks = work.rises[p] < -1.0 || work.loose_m[p] > 12.0;
                if y.wet > WET_ABOVE.value && y.mean_c > 1.5 && flat < SWAMP_SLOPE.value && sinks { m.set(Marks::SWAMP); }
                if y.wet < DESERT_BELOW.value { m.set(Marks::DESERT); }
                if y.mean_c > 21.0 && y.wet > 1.1 && flat < 0.03 { m.set(Marks::TROPICAL_SOIL); }
                // The oldest rock was a sea floor long before the first age.
                if work.age == 0 && grain.heap(times(net.arrow(p), radius / 70.0), 4, 0.55) > 0.12 { m.set(Marks::FIRST_SEA); }
            }
            if work.ice_m.get(p).is_some_and(|i| *i > 0.0) || work.iced.get(p).is_some_and(|i| *i > 0.2) { m.set(Marks::ICE); }
            m
        })
        .collect();
    work.marks = marks;
}

/// The sea in a stretch of an age, through most of which it stands `stands` metres higher
/// than at its end. It comes in over the low ground and draws back again. Where it is warm
/// and clear shells and reefs build up toward its surface, on whatever rivers have brought
/// before; and in wet country a belt of swamp goes in and out with its shore. Much of what
/// lies under the plains of a continent was laid like this.
pub(crate) fn seas(work: &mut Work, stands: f64, million_years: f64, rocks: &Rocks) {
    let net = work.net.clone();
    let grain = Grain::new(work.chance.why("sand or mud").nth(work.age as i64));
    let (radius, sea_m, age) = (work.settings.radius_km, work.sea_m + stands, work.age as u8);
    // The ground as it lies half way through the stretch.
    let ground: Vec<f64> = work.height.iter().zip(&work.rises).map(|(h, r)| h + r * million_years * 0.5).collect();
    let sea = sea_of(&net, &ground, sea_m, INLAND_SEA_KM2.value);
    let mut layers = std::mem::take(&mut work.layers);
    // What each place was marked with, and metres of lime and of what a swamp leaves.
    let laid: Vec<(Marks, f64)> = layers
        .par_iter_mut()
        .enumerate()
        .with_min_len(256)
        .map(|(p, c)| {
            let mut m = Marks::default();
            let deep = sea_m - ground[p];
            // Far below the highest shore, or far above it, or behind a rim.
            if !sea[p] && deep > 0.0 || deep < -DAMMED_M.value { return (m, 0.0); }
            let y = Year::of(&work.warmth[p], &work.rain[p]);
            let coarse = grain.heap(times(net.arrow(p), radius / 24.0), 3, 0.5);
            let loose = work.loose_m[p];

            // The rising sea dams the rivers behind its shore. Peat keeps pace with it, and
            // the mud of the flood buries it.
            let level = || net.around(p).iter().all(|q| (ground[*q as usize] - ground[p]).abs() < SWAMP_SLOPE.value * 1000.0 * far_km(&net, radius, p, *q as usize));
            let peat = if deep < stands && y.wet > WET_ABOVE.value && y.mean_c > 1.5 && level() { PEAT_LEAVES.value } else { 0.0 };
            if peat > 0.0 { m.set(Marks::SWAMP); }

            let (mut lime, mut kind) = (0.0, rocks.limestone);
            if deep > 0.0 {
                if deep < 200.0 { m.set(Marks::SHALLOW_SEA); }
                if deep < 70.0 && y.mean_c > 20.0 && loose < 40.0 { m.set(Marks::REEF); }
                // Out where no sand comes, the shells are of small drifting things. They live
                // in cooler water than reefs do, and what lies deep gets them too.
                let drifting = deep > REEFS_DROWN_M.value || deep > 70.0 && coarse < 0.25;
                let (fast, warm) = if !drifting {
                    (REEFS_BUILD.value, maths::ease(9.0, 25.0, y.mean_c))
                } else {
                    (if work.land_crust[p] { CHALK_FALLS.value } else { OOZE_FALLS.value }, maths::ease(4.0, 16.0, y.mean_c))
                };
                let clear = warm * (1.0 - maths::ease(20.0, 160.0, loose));
                if deep < LIME_MELTS_M.value { lime = (fast * clear * million_years).min((deep - 4.0).max(0.0) / FLOOR_KEEPS.value); }
                if drifting {
                    // In deep water beside a land as much of it is the finest mud as is shells.
                    kind = if deep > REEFS_DROWN_M.value && coarse > 0.0 { rocks.shale } else { rocks.chalk };
                }
            }
            if lime < 2.0 { lime = 0.0; }
            if peat + lime > 0.0 {
                let below = if peat <= 0.0 && deep < 40.0 && coarse > 0.0 { rocks.sandstone } else { rocks.shale };
                column::lay_on(c, below, (loose * PRESSED.value) as f32, age);
                column::lay_on(c, rocks.shale, peat as f32, age);
                column::lay_on(c, kind, lime as f32, age);
            }
            (m, peat + lime)
        })
        .collect();
    work.layers = layers;
    for (p, (marks, metres)) in laid.iter().enumerate() {
        work.marks[p].set(marks.0);
        if *metres > 0.0 {
            work.height[p] += metres * FLOOR_KEEPS.value;
            work.crust_km[p] += metres / 1000.0;
            work.loose_m[p] = 0.0;
        }
    }
    lay_bare(work, rocks);
}

/// What the mud and sand that rivers brought to a place turn into, after what kind of place
/// it was.
fn brought(work: &Work, p: usize, coarse: f64, rocks: &Rocks) -> RockId {
    let (m, deep) = (work.marks[p], work.sea_m - work.height[p]);
    if m.has(Marks::SWAMP) {
        rocks.shale
    } else if m.has(Marks::DESERT) {
        if Year::of(&work.warmth[p], &work.rain[p]).mean_c > 8.0 { rocks.red_sandstone } else { rocks.sandstone }
    } else if m.has(Marks::DELTA) {
        if coarse > -0.2 { rocks.sandstone } else { rocks.shale }
    } else if work.water[p] == Water::Sea {
        // Sand stays near the shore, mud goes further.
        if deep < 40.0 && coarse > 0.0 { rocks.sandstone } else { rocks.shale }
    } else if slope(work, p) > 0.008 || coarse > 0.35 {
        rocks.sandstone
    } else {
        rocks.shale
    }
}

/// What lay loose at the top when the last age ended is rock by the time this one has begun
/// its work, and belongs to the age that laid it: many a coal seam lies in no more than some
/// ten metres of mud.
pub(crate) fn harden(work: &mut Work, rocks: &Rocks) {
    let Some(laid_in) = work.age.checked_sub(1) else { return };
    let grain = Grain::new(work.chance.why("sand or mud").nth(laid_in as i64));
    let (net, radius) = (work.net.clone(), work.settings.radius_km);
    let mut layers = std::mem::take(&mut work.layers);
    layers.par_iter_mut().enumerate().with_min_len(256).for_each(|(p, c)| {
        let coarse = grain.heap(times(net.arrow(p), radius / 24.0), 3, 0.5);
        column::lay_on(c, brought(work, p, coarse, rocks), (work.loose_m[p] * PRESSED.value) as f32, laid_in as u8);
    });
    work.layers = layers;
    work.loose_m.iter_mut().for_each(|m| *m = 0.0);
    lay_bare(work, rocks);
}

/// Turns what the age has laid down into rock, after what kind of place it was, and lets
/// salt and the ooze of the deep add theirs.
pub(crate) fn lay(work: &mut Work, past: &mut Past, crust: &Crust, rocks: &Rocks) {
    let net = work.net.clone();
    let n = net.len();
    let age = work.age as u8;
    let grain = Grain::new(work.chance.why("sand or mud").nth(work.age as i64));
    let radius = work.settings.radius_km;

    struct Laid { height: f64, crust_km: f64, loose_m: f64 }
    let mut layers = std::mem::take(&mut work.layers);
    let laid: Vec<Laid> = layers
        .par_iter_mut()
        .enumerate()
        .with_min_len(256)
        .map(|(p, c)| {
            let m = work.marks[p];
            let y = Year::of(&work.warmth[p], &work.rain[p]);
            let deep = work.sea_m - work.height[p];
            let sea = work.water[p] == Water::Sea;
            let loose = work.loose_m[p];
            let pressed = (loose - STAYS_LOOSE.value).max(0.0) * PRESSED.value;
            let coarse = grain.heap(times(net.arrow(p), radius / 24.0), 3, 0.5);
            let (mut up, mut more_km) = (0.0, 0.0);
            column::lay_on(c, brought(work, p, coarse, rocks), pressed as f32, age);

            if sea && deep > 0.0 {
                let mud = maths::ease(20.0, 160.0, loose);
                if m.has(Marks::SHUT_IN_SEA) && y.wet < 0.75 {
                    let salt = SALT_LEFT.value * (1.0 - mud) * maths::ease(0.75, 0.25, y.wet).max(0.15);
                    column::lay_on(c, rocks.salt, salt as f32, age);
                    // The basin sinks under its salt and takes a little more.
                    up += (salt * 0.35).min(deep * 0.8);
                    more_km += salt / 1000.0;
                } else if deep >= LIME_MELTS_M.value {
                    column::lay_on(c, rocks.shale, 45.0, age);
                    more_km += 0.045;
                }
            } else if m.has(Marks::SALT_LAKE) {
                column::lay_on(c, rocks.salt, 12.0, age);
            }
            Laid { height: work.height[p] + up, crust_km: work.crust_km[p] + more_km, loose_m: loose.min(STAYS_LOOSE.value) }
        })
        .collect();
    work.layers = layers;
    for (p, l) in laid.iter().enumerate() {
        work.height[p] = l.height;
        work.crust_km[p] = l.crust_km;
        work.loose_m[p] = l.loose_m;
    }
    past.marks.push(work.marks.iter().map(|m| m.0).collect());
    if past.cut.len() < past.marks.len() { past.cut.resize(past.marks.len(), vec![0.0; n]); }
    past.fold = crust.fold.clone();
    lay_bare(work, rocks);
}
