//! Rivers wear the land (design page 3). They cut, carry and lay down, through all the
//! ages, and run at the end where they have cut.
//!
//! # How a planet comes to have level ground and steep ground side by side
//!
//! Page 3 leaves this open: five ways gave land that was too steep everywhere or too flat
//! everywhere. This is what we think goes wrong, what is done here, and what a small trial
//! said about it.
//!
//! **One kind of ground gives one kind of land.** Where a river only cuts, its slope is
//! set by how fast the land rises, how readily the rock wears and how much water passes.
//! With one rock everywhere, any wear that is slow enough to leave the ranges steep leaves
//! the rest rough, and any that levels the rest takes the ranges with it. Turning the wear
//! up or down only moves the whole planet from the first fault to the second. Both kinds
//! of land come at once only where the ground itself is of two kinds. So:
//!
//! 1. *Hard rock and soft rock stay far apart.* Granite wears ten times more slowly than
//!    shale, and shale more slowly than loose ground. A slope is steeper in the same
//!    measure, so a rising range with granite at its heart is steep while the shale beside
//!    it is worn low.
//! 2. *The wear is slow.* The pace stands towards the slow end of what has been measured.
//!    Faster, and a range is cut down as quickly as it rises.
//! 3. *What a river lays down is a third kind of ground.* It remembers it (`loose_m`). A
//!    river keeps a gentle slope in it, and the line between plain and mountain is the
//!    line where solid rock comes out, which is why it is sharp.
//! 4. *Every river has a grade and stops there* (see [`grade`]). Below it, it lays down
//!    what it has until its bed is graded; what is worn down to grade stays as it is, and
//!    does not go on sinking toward the sea for ever.
//! 5. *A river lays down over its whole plain.* It wanders, and the low ground beside it is
//!    filled to its own height ([`spread`]), so a plain is level across, and not only along
//!    the river. Hollows, too, are filled from the bottom and end with level floors: rifts,
//!    the foot of a range that bends the crust down, lakes. A hollow in dry country has no
//!    way out, keeps everything, and becomes a plain between ranges.
//! 6. *Little rain leaves high plains high.* Power goes with water. In a dry upland only
//!    the large river that comes from elsewhere has any, so it saws a canyon into land
//!    that stays level.
//! 7. *Not every place is a river.* What falls on a point's own ground runs down hillsides
//!    in small brooks, and where the ground leans too little for them they cut nothing. So
//!    a high plain lies as it was laid until a valley has eaten its way to it. In the ages,
//!    where a point is three kilometres wide, a river has a gorge of its own width in it,
//!    and the ground beside the gorge goes only as fast as its sides draw back.
//! 8. *Limestone drinks its water.* No stream forms on it, a river from elsewhere cuts
//!    through, and the rock goes away dissolved, all of it at the same slow pace.
//!
//! **What holds land up.** Rivers in soft rock bring any land down to their grade within
//! some ten million years, on this ball as on the Earth: the pace hangs on the brooks at a
//! river's head and hardly on its length. So there are high plains only where something
//! still lifts them, or did so lately, or where the rock is hard. Three things do. The land
//! floats up again as it is worn, at once and not an age later ([`run`]). What lies below
//! the plates swells and sinks within some fifteen million years, and stands high over the
//! fires from far below and behind arcs (`Crust::swells`). And hard rock, dry air and
//! gorges narrower than the land between them make the wearing slow.
//!
//! What keeps the other side steep is that the plates lift some places and not others. A
//! river that was there before a range holds its course if it can cut as fast as the
//! ground rises. Its way is chosen on the ground as it was before the lift of a step, and
//! lift and cut are then reckoned together, so it saws its gorge or is beaten, and nobody
//! decides which.
//!
//! **What was tried.** The first of these formulas (points 1 to 6, with rock cut twice as
//! fast as now), written down again in a few lines of another language, without sky and
//! without plates and with a cruder sea, on a flat patch of 300 by 240 km with points 3 km
//! apart: rough low land of shale, and in it a strip of granite 60 km wide that is
//! lifted by 150 m a million years for one age. Three throws of the points agreed within
//! two in a hundred. *Level* is land that leans less than 1 in 100 to every neighbour,
//! *steep* more than 1 in 10 to one of them.
//!
//! | | level | steep | |
//! |---|---|---|---|
//! | As it stands here | 67 | 30 | peaks at 4,300 m |
//! | One rock everywhere | 72 | 0 | the steep half hangs on the contrast of rocks |
//! | Five times the wear | 73 | 0 | peaks at 1,000 m |
//! | A fifth of the wear | 54 | 27 | a table of rock 5,700 m high |
//! | Nothing laid down | 55 | 27 | plains narrower, and rougher |
//! | 5 steps to the age, 40 steps | 57, 71 | 34, 28 | more steps, wider plains |
//! | One age later, two | 73, 74 | 1, 0 | hills of 600 m, then of 300 |
//!
//! So laying down widens the plains and makes them even, but it does not make them alone,
//! as we had thought: rock of two kinds and a slow pace do more. A sea that stands 70 m
//! higher and then falls gave no more level land on that patch. It is kept for what it lays
//! down (`strata::seas`) and for what it does to coasts.
//!
//! **What whole planets said** (`iso-run look --counts`, planets 1, 3 and 7 at full size,
//! means; the Earth without its ice sheets has its middle height at 376 m).
//!
//! | | middle height | over 300 m and level | level | steep | canyons |
//! |---|---|---|---|---|---|
//! | Before the last three things above | 92 m | 0.4 | 25 | 15 | 1 km |
//! | With them | 217 m | 6.8 | 15 | 22 | 31 km |
//!
//! *Level* leans less than 1 in 100 to every neighbour, *steep* more than 1 in 10 to one;
//! parts in 100 of the land. The middle height stays below the Earth's for a reason that a
//! small ball has honestly: its rivers are a hundred or two hundred kilometres long and not
//! three thousand, so a plain graded from the coast to its heart rises by a hundred metres
//! and not by five hundred.

pub(crate) mod flood;
pub(crate) mod grade;
pub(crate) mod shore;

use crate::net::LOT;
use crate::rivers::WIDE_M;
use crate::work::{Marks, Work};
use crate::{Lake, Net, Water};
use base::*;
use flood::{Drains, NONE, flood, sea_of};
use grade::{Basin, Cell, Rivers, behaves, lay_out, valleys};
use rayon::prelude::*;
use shore::{Bringing, Shore};
use std::sync::Arc;

base::givens! { pub(crate) GIVENS:
    /// How much higher the sea stands through most of a long age than at its end.
    SEA_STANDS_M = 70.0, "m", Unchecked, "slow swings of the sea were 50 to 100 m, Miller and others 2005";
    /// An age shorter than this sees a part of that only.
    STANDS_MY = 20.0, "million years", Chosen, "time between large swings of the sea";
    /// Share of the age after which it begins to fall.
    FALLS_AFTER = 0.6, "share", Chosen, "";
    /// Water joined over at least this much is an inland sea, and no lake.
    INLAND_SEA_KM2 = 3000.0, "km²", Chosen, "a sea one can see from far away";
    /// Share of the rain that runs off even in the driest land, in storms.
    STORMS_RUN = 0.04, "share", Unchecked, "wadis";
    /// How far one way down differs from another in rock too fine to be on the map, at the
    /// usual setting of wandering rivers.
    ROUGH = 0.35, "spread", Chosen, "crooked valleys instead of rows";
    /// How many times its own width the loops of a river reach. In the time of a cold spell it cuts down no wider.
    LOOPS_WIDE = 12.0, "ratio", Unchecked, "meander belts, Leopold and Wolman 1960; the valleys that rivers cut to the lowered sea are one to a few kilometres wide";
    /// Soil creeps, washes and slips downhill and rounds off what the streams leave between them: so fast on shale, more slowly on harder rock, which gives less soil.
    CREEPS = 0.1, "m² a year", Unchecked, "0.005 to 0.05 for creep alone, Fernandes and Dietrich 1997; 0.02 to 0.2 with the small slides that a net of 700 m cannot show, Martin and Church 1997";
    /// Loose ground as deep as this over limestone keeps its streams on the surface.
    SEALS_M = 10.0, "m", Chosen, "boulder clay and loess on the chalk of England and Picardy carry ponds and brooks";
    /// A river spreads its load over ground beside it that gathers this many times less
    /// water than it does.
    COMMANDS = 8.0, "ratio", Chosen, "a stream does not flood a river";
}

/// How often cutting and laying down are gone through before a step is taken as settled.
/// Yuan and others find that a handful is enough at the loads of ordinary rivers.
const ROUNDS: usize = 3;

/// Lets rain and rivers work for so long, in so many steps. The land rises by `rises` as
/// they do, and floats up when they have made it lighter: `floats` is told the metres of
/// rock gained or lost at each point and says how far each point goes up for it. If `stop`
/// says so, it ends after the step it is in, with everything in order.
///
/// Gives the metres that each point has floated up.
pub(crate) fn run(work: &mut Work, million_years: f64, steps: usize, floats: &dyn Fn(&[f64]) -> Vec<f64>, stop: &dyn Fn() -> bool) -> Vec<f64> {
    if work.net.is_empty() || work.height.len() != work.net.len() {
        return vec![0.0; work.height.len()];
    }
    let steps = steps.max(1);
    let mut floated = vec![0.0; work.height.len()];
    let step = million_years / steps as f64;
    let mut ground = Ground::new(work);
    let stands = sea_stands(million_years);
    if step > 0.0 {
        for s in 1..=steps {
            let done = s as f64 / steps as f64;
            let sea = work.sea_m + stands * (1.0 - maths::ease(FALLS_AFTER.value, 1.0, done));
            let gained = ground.step(work, step, sea, None);
            // The rock below gives way within some ten thousand years, so for rivers it is
            // at once. A plain worn down by a metre lies seven parts in fifty lower for it.
            let up = floats(&gained);
            work.height.par_iter_mut().zip(&up).with_min_len(LOT).for_each(|(h, u)| *h += u);
            floated.par_iter_mut().zip(&up).with_min_len(LOT).for_each(|(f, u)| *f += u);
            if stop() {
                break;
            }
        }
    }
    see_water(work, &ground);
    floated
}

/// Every point shows its river from now on: what is left of a gorge narrower than the point
/// is opened to its whole width. For the finished net, where water and ways run over the
/// heights as they are.
pub(crate) fn open_gorges(work: &mut Work) {
    work.height.par_iter_mut().zip(work.gorge_m.par_iter_mut()).with_min_len(LOT).for_each(|(h, g)| {
        *h -= *g as f64;
        *g = 0.0;
    });
}

/// How much higher than at its end the sea stands through most of so long a time.
pub(crate) fn sea_stands(million_years: f64) -> f64 { SEA_STANDS_M.value * (million_years / STANDS_MY.value).min(1.0) }

/// Rivers at work for a short while with the sea at another height, round ice that stands
/// where `ice` says. For the cold spells.
pub(crate) fn while_cold(work: &mut Work, million_years: f64, sea_m: f64, ice: &[bool]) {
    if work.net.is_empty() || million_years <= 0.0 {
        return;
    }
    let mut ground = Ground::new(work);
    ground.step(work, million_years, sea_m, Some(ice));
}

/// What of a place does not change while the rivers work.
struct Ground {
    net: Arc<Net>,
    radius_km: f64,
    /// Run-off, and what open water would lose beyond its rain. m³ a second.
    runs: Vec<f32>,
    loses: Vec<f32>,
    /// How fast rivers cut, beside the usual.
    pace: f64,
    chance: Chance,
    /// Solid rock worn off since the start, for finding the layer that lies open; and how
    /// readily each kind of rock wears, as far as it is seen anywhere.
    worn_m: Vec<f32>,
    known: Vec<Option<(f64, f32)>>,
}

impl Ground {
    fn new(work: &mut Work) -> Ground {
        let net = Arc::clone(&work.net);
        let n = net.len();
        // Whoever moved the work to another net may have left these empty.
        work.loose_m.resize(n, 0.0);
        work.rises.resize(n, 0.0);
        work.wears.resize(n, 1.0);
        work.sinks.resize(n, 0.0);
        work.gorge_m.resize(n, 0.0);
        let set = &work.settings;
        let older = work.age + 1 < set.ages as usize;
        let pace = set.wear * if older { set.deep_time } else { 1.0 };
        let sky = work.rain.len() == n && work.warmth.len() == n;
        let water: Vec<(f32, f32)> = (0..n)
            .into_par_iter()
            .map(|p| if sky { yearly_water(&work.warmth[p], &work.rain[p], net.area_km2[p]) } else { (0.0, 0.0) })
            .collect();
        let layered = work.layers.len() == n && work.rock.len() == n;
        let mut known: Vec<Option<(f64, f32)>> = Vec::new();
        if layered {
            for (rock, ways) in work.rock.iter().zip(work.wears.iter().copied().zip(work.sinks.iter().copied())) {
                if known.len() <= rock.index() {
                    known.resize(rock.index() + 1, None);
                }
                let seen = &mut known[rock.index()];
                *seen = seen.or(Some(ways));
            }
        }
        Ground {
            radius_km: set.radius_km,
            pace,
            chance: work.chance.why("which way a river wanders"),
            runs: water.iter().map(|w| w.0).collect(),
            loses: water.iter().map(|w| w.1).collect(),
            worn_m: if layered { vec![0.0; n] } else { Vec::new() },
            known,
            net,
        }
    }

    /// The ways of water with the sea at a height, and which points are sea.
    fn drains(&self, work: &Work, sea_m: f64) -> (Vec<bool>, Drains) {
        let sea = sea_of(&self.net, &work.height, sea_m, INLAND_SEA_KM2.value);
        let river = |p: usize| if work.gorge_m[p] > 0.0 { (work.height[p] - work.gorge_m[p] as f64).max(sea_m + 0.1).min(work.height[p]) } else { work.height[p] };
        let top: Vec<f64> = (0..sea.len()).into_par_iter().map(|p| if sea[p] { sea_m } else { river(p) }).collect();
        let keeps = (work.down.len() == sea.len()).then_some(work.down.as_slice());
        let rough = ROUGH.value * work.settings.wandering_rivers;
        let drains = flood(&self.net, self.radius_km, &top, &sea, keeps, |p, q| {
            // The same for a pair of points at every step, since it stands for the rock.
            maths::exp(rough * (self.chance.nth(p as i64).nth(q as i64).unit() * 2.0 - 1.0))
        });
        (sea, drains)
    }

    /// One step of time. Gives the metres that each point of dry land has gained or lost.
    fn step(&mut self, work: &mut Work, step: f64, sea_m: f64, ice: Option<&[bool]>) -> Vec<f64> {
        let n = self.net.len();
        // Ways are found before the land rises, so that a river meets a range in its own
        // bed and not as a lake behind it.
        let (sea, drains) = self.drains(work, sea_m);
        let stretches = drains.stretches();
        let (mut cells, mut basins) = lay_out(&drains, &stretches);
        let creeps = if ice.is_none() { self.creep(work, step, &sea) } else { vec![0.0; n] };
        self.fill_in(work, step, ice, &drains, &creeps, &mut cells);

        let rivers = Rivers::of(step, self.pace, work.settings.river_load, work.settings.wandering_rivers);
        valleys(&mut cells, &mut basins, &stretches).par_iter_mut().for_each(|v| {
            v.gather(rivers.wander, step);
            if ice.is_some() {
                for c in v.cells.iter_mut() {
                    let wide_m = LOOPS_WIDE.value * WIDE_M.value * maths::sqrt(c.water.max(0.0));
                    c.works = (wide_m / (1000.0 * maths::sqrt(c.km2 as f64))).min(1.0);
                }
            }
            for _ in 0..ROUNDS {
                v.cut(&rivers);
                v.carry(&rivers, false);
            }
        });
        let low = self.low_ground(&drains, &mut cells);
        valleys(&mut cells, &mut basins, &stretches).par_iter_mut().for_each(|v| {
            v.cut(&rivers);
            v.carry(&rivers, true);
        });

        let before: Vec<f64> = (0..n).into_par_iter().map(|p| work.height[p] + work.rises[p] * step).collect();
        let mut height: Vec<f64> = before.par_iter().zip(&creeps).with_min_len(LOT).map(|(b, c)| b + c).collect();
        for c in &cells {
            height[c.at as usize] = c.mean;
            work.gorge_m[c.at as usize] = (c.mean - c.now) as f32;
        }
        spread(&low, &cells, &mut height);
        fill_hollows(&drains, &stretches, &cells, &basins, &mut height, &mut work.gorge_m);

        // The sea takes what comes out of the rivers and off the cliffs.
        let shore = Shore { net: &self.net, radius_km: self.radius_km, sea: &sea, sea_m, step };
        let mut bringing = Bringing::nothing(n);
        for c in &cells {
            let end = drains.down[c.at as usize] as usize;
            if c.leaves > 0.0 && sea[end] {
                bringing.by_river(end, c.leaves);
            }
        }
        if ice.is_none() {
            for (p, now) in shore.waves(&height, &work.loose_m, &work.wears, grade::LOOSE_WEARS.value, &mut bringing) {
                height[p as usize] = now;
            }
        }
        // Metres of loose ground laid under the sea, where the floor rises by less.
        let under_sea = shore.settle(&mut height, bringing);
        let gained = self.write_down(work, &before, height, &under_sea, sea_m);
        work.down = drains.down;
        gained
    }

    /// Metres that creeping soil brings to each point of dry land or takes from it. What
    /// goes from one point comes to its neighbour, and nothing creeps so far that a hill
    /// would become a hollow.
    fn creep(&self, work: &Work, step: f64, sea: &[bool]) -> Vec<f64> {
        let net = &self.net;
        let pace = |p: usize| if work.loose_m[p] > 1.0 { 1.0 } else { work.wears[p].min(1.0) };
        (0..net.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                if sea[p] { return 0.0; }
                let around = net.around(p);
                // Between two points as much creeps as the harder of them lets go. Six
                // neighbours at a distance d share an area of 0.87 d², which makes two
                // thirds of what each of them alone would level.
                let most = 0.9 / around.len() as f64;
                around
                    .iter()
                    .map(|o| {
                        let q = *o as usize;
                        if sea[q] { return 0.0; }
                        let far_m = place_far(net, self.radius_km, p, q) as f64;
                        let share = (2.0 / 3.0 * CREEPS.value * self.pace * pace(p).min(pace(q)) * step * 1.0e6 / (far_m * far_m)).min(most);
                        share * (work.height[q] - work.height[p])
                    })
                    .sum::<f64>()
            })
            .collect()
    }

    /// Tells every cell what the ground there is like.
    fn fill_in(&self, work: &Work, step: f64, ice: Option<&[bool]>, drains: &Drains, creeps: &[f64], cells: &mut [Cell]) {
        cells.par_iter_mut().for_each(|c| {
            let p = c.at as usize;
            let down = drains.down[p] as usize;
            let (quick, steep, stands, holds) = behaves(work.wears[p], self.pace);
            (c.quick, c.steep, c.stands, c.holds, c.works) = (quick, steep, stands, holds, 1.0);
            // Under loose ground the water does not find its way into the rock.
            c.sinks = if work.loose_m[p] < SEALS_M.value { work.sinks[p] } else { 0.0 };
            c.asleep = ice.is_some_and(|i| i[p]);
            c.km2 = self.net.area_km2[p].max(1e-6);
            // Where the only point of a catchment ends in itself, the way is nought; it
            // is given the width of the point.
            c.far_m = if down == p {
                maths::sqrt(c.km2 as f64) as f32 * 1000.0
            } else {
                place_far(&self.net, self.radius_km, p, down)
            };
            (c.runs, c.loses) = (self.runs[p], self.loses[p]);
            let runs_m = c.runs as f64 * grade::YEAR_S / (c.km2 as f64 * 1.0e6);
            c.melts = (runs_m * step * self.pace * if work.sinks[p] > 0.0 { grade::LIME_MELTS.value } else { grade::MELTS.value }) as f32;
            let deep = work.gorge_m[p] as f64;
            c.ground = work.height[p] + work.rises[p] * step + creeps[p];
            c.before = c.ground - deep;
            c.bed = c.before - (work.loose_m[p] - deep).max(0.0);
            (c.now, c.mean) = (c.before, c.ground);
            c.base = if drains.at[down] == NONE { drains.level[down] } else { c.before };
        });
    }

    /// Which points lie beside a larger river and lower than it, and how much each would
    /// take before it is level with the river. Asked on the heights as they are now.
    fn low_ground(&self, drains: &Drains, cells: &mut [Cell]) -> Vec<(u32, u32, f64)> {
        let low: Vec<(u32, u32, f64)> = (0..cells.len())
            .into_par_iter()
            .filter_map(|i| {
                let c = &cells[i];
                if c.pool != NONE || c.asleep {
                    return None;
                }
                let mut river: Option<usize> = None;
                for o in self.net.around(c.at as usize) {
                    let j = drains.at[*o as usize];
                    if j == NONE {
                        continue;
                    }
                    let r = &cells[j as usize];
                    let floods = r.pool == NONE && r.load > 0.0 && r.now > c.mean && r.water > COMMANDS.value * c.water + 1e-6;
                    if floods && river.is_none_or(|k| r.water > cells[k].water) {
                        river = Some(j as usize);
                    }
                }
                river.map(|j| (i as u32, j as u32, cells[j].now - c.mean))
            })
            .collect();
        for (i, j, lacks) in &low {
            let km2 = cells[*i as usize].km2 as f64;
            cells[*j as usize].thirst += lacks * km2;
        }
        low
    }

    /// Puts the new heights into the work, and what follows from them: the loose ground,
    /// the thickness of the crust, and the layer of rock that lies open. Gives what was
    /// gained and lost above the water; the floor of the sea has sunk under its mud already.
    fn write_down(&mut self, work: &mut Work, before: &[f64], height: Vec<f64>, under_sea: &[(u32, f64)], sea_m: f64) -> Vec<f64> {
        let n = height.len();
        let mut mud = vec![0f64; n];
        for (p, m) in under_sea {
            mud[*p as usize] += m;
        }
        let changed: Vec<(f64, f64)> = (0..n)
            .into_par_iter()
            .map(|p| {
                let up = if mud[p] > 0.0 { mud[p] } else { height[p] - before[p] };
                let loose = work.loose_m[p] + up;
                // What is taken beyond the loose ground comes off the solid rock.
                (loose.max(0.0), (-loose).max(0.0))
            })
            .collect();
        let gained = (0..n).into_par_iter().with_min_len(LOT).map(|p| if mud[p] > 0.0 { 0.0 } else { height[p] - before[p] }).collect();
        if work.crust_km.len() == n {
            for p in 0..n {
                let up = changed[p].0 - work.loose_m[p] - changed[p].1;
                work.crust_km[p] = (work.crust_km[p] + up / 1000.0).max(1.0);
            }
        }
        if !self.worn_m.is_empty() {
            for p in 0..n {
                self.worn_m[p] += changed[p].1 as f32;
                let deep = self.worn_m[p];
                let Some(layer) = work.layers[p].iter().find(|l| deep < l.to_m) else { continue };
                if layer.rock != work.rock[p] {
                    // A rock that lies open nowhere yet keeps the ways of the one above.
                    if let Some(Some((wears, sinks))) = self.known.get(layer.rock.index()) {
                        work.rock[p] = layer.rock;
                        work.wears[p] = *wears;
                        work.sinks[p] = *sinks;
                    }
                }
            }
        }
        if work.marks.len() == n {
            for (p, _) in under_sea {
                if height[*p as usize] > sea_m {
                    work.marks[*p as usize].set(Marks::DELTA);
                }
            }
        }
        for (loose, c) in work.loose_m.iter_mut().zip(&changed) {
            *loose = c.0;
        }
        work.height = height;
        gained
    }
}

fn place_far(net: &Net, radius_km: f64, a: usize, b: usize) -> f32 {
    (crate::place::far_km(net, radius_km, a, b) * 1000.0) as f32
}

/// Fills the low ground beside rivers with the share of its wants that the river had.
fn spread(low: &[(u32, u32, f64)], cells: &[Cell], height: &mut [f64]) {
    for (i, j, lacks) in low {
        height[cells[*i as usize].at as usize] += lacks * cells[*j as usize].quenched;
    }
}

/// Lays what came into each hollow on its floor, the deepest places first, so that the
/// floor ends level.
fn fill_hollows(drains: &Drains, stretches: &[flood::Stretch], cells: &[Cell], basins: &[Basin], height: &mut [f64], gorge_m: &mut [f32]) {
    let filled: Vec<Vec<(u32, f64)>> = stretches
        .par_iter()
        .map(|s| {
            let mut inside: Vec<(u32, u32)> = s
                .cells
                .clone()
                .filter(|i| drains.pool[*i] != NONE && basins[drains.pool[*i] as usize].laid > 0.0)
                .map(|i| (drains.pool[i], i as u32))
                .collect();
            inside.sort_unstable_by(|a, b| {
                let (x, y) = (cells[a.1 as usize].now, cells[b.1 as usize].now);
                a.0.cmp(&b.0).then(x.total_cmp(&y)).then(a.1.cmp(&b.1))
            });
            let mut out = Vec::new();
            for pool in inside.chunk_by(|a, b| a.0 == b.0) {
                let to = level_with(pool.iter().map(|(_, i)| (cells[*i as usize].now, cells[*i as usize].km2 as f64)), basins[pool[0].0 as usize].laid);
                for (_, i) in pool {
                    let c = &cells[*i as usize];
                    if c.now < to {
                        out.push((c.at, to));
                    }
                }
            }
            out
        })
        .collect();
    for (p, to) in filled.into_iter().flatten() {
        let p = p as usize;
        height[p] = height[p].max(to);
        gorge_m[p] = (height[p] - to) as f32;
    }
}

/// The height at which so much, in metres on a square kilometre, comes to lie level over
/// floors given from the lowest up with their areas.
fn level_with(floors: impl Iterator<Item = (f64, f64)>, much: f64) -> f64 {
    let (mut level, mut km2, mut left) = (f64::MIN, 0.0, much);
    for (floor, area) in floors {
        if km2 > 0.0 {
            let takes = (floor - level) * km2;
            if takes >= left {
                return level + left / km2;
            }
            left -= takes;
        }
        level = floor;
        km2 += area;
    }
    if km2 > 0.0 { level + left / km2 } else { level }
}

/// Water of an ordinary year at a place: what runs off, and what open water there would
/// lose beyond the rain that falls on it, in m³ a second. The sun's thirst is Turc's
/// (1954), found on 254 river basins of all climates.
pub(crate) fn yearly_water(warmth: &[f32; 12], rain: &[f32; 12], km2: f32) -> (f32, f32) {
    let mean = warmth.iter().map(|c| *c as f64).sum::<f64>() / 12.0;
    let falls: f64 = rain.iter().map(|r| *r as f64).sum();
    let warm = mean.max(-10.0);
    let thirst = (300.0 + 25.0 * warm + 0.05 * warm * warm * warm).max(50.0);
    let share = falls / thirst;
    let rises = if share < 0.316 { falls } else { falls / maths::sqrt(0.9 + share * share) };
    let runs = (falls - rises).max(falls * STORMS_RUN.value);
    // A millimetre on a square kilometre is a thousand m³.
    let to_flow = km2 as f64 * 1000.0 / 31_536_000.0;
    ((runs * to_flow) as f32, ((thirst * 1.2 - falls) * to_flow) as f32)
}

/// Writes down where water stands and runs with the sea where the age leaves it.
fn see_water(work: &mut Work, ground: &Ground) {
    let n = ground.net.len();
    let (sea, drains) = ground.drains(work, work.sea_m);
    let stretches = drains.stretches();
    let (mut cells, mut basins) = lay_out(&drains, &stretches);
    ground.fill_in(work, 0.0, None, &drains, &vec![0.0; n], &mut cells);
    valleys(&mut cells, &mut basins, &stretches).par_iter_mut().for_each(|v| v.gather(0.0, 0.0));

    let mut flow = vec![0f64; n];
    let mut water: Vec<Water> = sea.iter().map(|s| if *s { Water::Sea } else { Water::Dry }).collect();
    let mut lakes: Table<LakeId, Lake> = Table::new();
    let mut names: Vec<Option<LakeId>> = vec![None; basins.len()];
    for (i, c) in cells.iter().enumerate() {
        let p = c.at as usize;
        flow[p] = c.water;
        let k = drains.pool[i];
        if k == NONE {
            continue;
        }
        let b = &basins[k as usize];
        let stands = b.floor + (b.level - b.floor) * if b.is_shut() { (b.comes / b.wants.max(1e-12)).clamp(0.0, 1.0) } else { 1.0 };
        // Less than a metre is a wet place, and no lake.
        if stands - c.now < 1.0 {
            continue;
        }
        let name = *names[k as usize].get_or_insert_with(|| {
            let mouth = drains.pools[k as usize].mouth;
            let outlet = (!b.is_shut() && mouth != NONE).then(|| drains.order[mouth as usize]);
            lakes.add(Lake { level_m: (stands - work.sea_m) as f32, salt: b.is_shut(), outlet })
        });
        water[p] = Water::Lake(name);
        if b.is_shut() && work.marks.len() == n {
            work.marks[p].set(Marks::SALT_LAKE);
        }
    }
    work.flow = flow;
    work.water = water;
    work.lakes = lakes;
    work.order = drains.whole_order();
    work.down = drains.down;
}
