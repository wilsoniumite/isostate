//! What rivers do to their beds in one step of time.
//!
//! Every river works towards its **graded** bed (Gilbert 1877, Mackin 1948): the slope at
//! which it can just carry what comes down to it. Above that slope it cuts, below it it
//! lays down. The more water passes, the gentler that slope (Flint 1974): four metres in
//! a kilometre for a brook that drains one square kilometre of loose ground, half a metre
//! for a river that drains a thousand. In hard rock it is steeper, and a heavy load makes
//! it steeper too.
//!
//! ```text
//! graded height  =  height of the next point  +  distance x graded slope
//! ```
//!
//! How fast a bed above grade is cut down goes with the stream's power: what it is
//! steeper than graded, times the root of the water, times how readily the rock wears.
//! This is the stream power law with a threshold.
//!
//! The heights at the end of the step are found from the sea upwards, each from the new
//! height of the one below it (Braun and Willett 2013), so a step can be millions of
//! years long and nothing swings. What was cut away is then followed down the river and
//! laid where the bed lies below grade (Davy and Lague 2009). Since the two depend on
//! one another they are gone through a few times (Yuan, Braun, Guerit, Rouby and
//! Cordonnier 2019).

use super::flood::{Drains, NONE, Stretch, part};
use base::maths;

/// One point of dry land while the rivers work on it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cell {
    /// The point of the net.
    pub at: u32,
    /// The next one down, as a place in the same stretch; `NONE` where the way ends.
    pub to: u32,
    /// The hollow it lies in and the one that runs over here, counted within the stretch.
    pub pool: u32,
    pub spills: u32,
    /// Under ice, where no river runs.
    pub asleep: bool,
    pub far_m: f32,
    pub km2: f32,
    /// What runs off here, and what the sun would take from open water here beyond the
    /// rain on it. Cubic metres a second.
    pub runs: f32,
    pub loses: f32,
    /// How fast it is cut, the slope a brook of one square kilometre is graded to in it,
    /// and the steepest slope it stands at.
    pub quick: f32,
    pub steep: f32,
    pub stands: f32,
    /// The slope at which a brook of one square kilometre no longer cuts the solid rock.
    pub holds: f32,
    /// Share of the water here that sinks into the rock, and metres of it that rain
    /// dissolves and carries off in the step.
    pub sinks: f32,
    pub melts: f32,
    /// Everything that passes, what of it runs underground, and the ground it comes from.
    pub water: f64,
    pub hidden: f64,
    pub above_km2: f64,
    /// Root of the square metres of ordinary ground that would give this much water.
    pub root: f64,
    /// Share of the ground here that the river comes to work on in the time there is. Slopes
    /// follow their river down within some million years; in a short spell it cuts a trench
    /// as wide as its loops, and the ground beside that stays.
    pub works: f64,
    /// The graded slope here beside that of a brook of one square kilometre, and the same
    /// for the slope at which solid rock is no longer cut.
    pub gentle: f64,
    pub brook: f64,
    /// Height of the river before the step with the lift of the step already in it, the top
    /// of the solid rock below it, and its height after.
    pub before: f64,
    pub bed: f64,
    pub now: f64,
    /// The mean of the ground beside it, before and after. It lies higher than the river
    /// where the valley does not take up all the ground that the point stands for.
    pub ground: f64,
    pub mean: f64,
    /// Share of the ground that a deeper bed takes with it at once, and the share of what
    /// still stands above the river that its sides lose in the step.
    pub wide: f64,
    pub sides: f64,
    /// Height of the water it ends in, if it does.
    pub base: f64,
    /// What arrives from above, in metres on a square kilometre.
    pub load: f64,
    /// What it takes beyond the end.
    pub leaves: f64,
    /// Metres that went off dissolved, which no river has to carry or lays down again.
    pub melted: f64,
    /// What the low ground beside a river could take, and the share of that it got.
    pub thirst: f64,
    pub quenched: f64,
}

/// A hollow while the rivers work.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Basin {
    /// Place in the stretch where it runs over, or `NONE`.
    pub mouth: u32,
    pub level: f64,
    pub floor: f64,
    pub comes: f64,
    pub above_km2: f64,
    pub wants: f64,
    /// Room for what rivers bring, and what they brought and left.
    pub room: f64,
    pub load: f64,
    pub laid: f64,
}

impl Basin {
    /// Does the sun take all the water that comes? Then nothing runs over the rim, and
    /// what the rivers bring stays.
    pub fn is_shut(&self) -> bool {
        self.comes <= self.wants
    }
    /// How full it is, 0 to 1.
    fn full(&self) -> f64 {
        if self.is_shut() { (self.comes / self.wants.max(1e-12)).clamp(0.0, 1.0) } else { 1.0 }
    }
}

base::givens! { pub(crate) GIVENS:
    /// How fast a river cuts shale: metres in a million years, for a slope of one and each
    /// metre of the root of its catchment. Measured values run from 1e-7 to 1e-5 a year;
    /// this one leaves of a range of granite, which is ten times slower, hills after two ages.
    CUTS_SHALE = 1.0, "a million years", Chosen, "within Stock and Montgomery 1999, and Harel, Mudd and Attal 2016; the age of the Appalachians and the Urals";
    /// The paces measured in rivers lie much further apart than the ranks in the facts, which stand for slopes and coasts too: granite and gneiss are cut a hundred times more slowly than mudstone. A hard rock's pace is its rank to this power.
    HARD_HOLDS = 1.5, "power", Unchecked, "Stock and Montgomery 1999: 1e-7 to 1e-6 for granite and gneiss, 1e-5 and more for soft rock";
    /// How readily loose ground wears, beside shale at 1.
    LOOSE_WEARS = 4.0, "ratio", Chosen, "gravel and silt under the same law";
    /// Slope at which a brook that drains one square kilometre of loose ground is graded.
    GRADE = 0.004, "rise over run", Unchecked, "lowland brooks and rivers from 10 to 100,000 km²: Rhine, Po, Mississippi";
    /// A stream with far more to carry than it has water for builds a fan. Steeper than this the stuff goes on by itself, in slides and floods of mud.
    FANS_LEAN = 0.08, "rise over run", Unchecked, "most fans of rubble below dry mountains lean two to six degrees";
    /// How the graded slope falls with the catchment: with this power of it.
    GRADE_FALLS = 0.3, "power", Unchecked, "the same; 0.2 to 0.4 in loose ground, Flint 1974";
    /// Run-off of ordinary ground, against which a river's water is measured.
    ORDINARY_RUNOFF_M = 0.3, "m a year", Unchecked, "mean run-off of the Earth's land";
    /// Water begins to cut solid ground where the area it has gathered, times the square of the slope, is more than this. Below a gentler slope there is no stream, only hillside: so a high plain lies as it was laid until a valley has eaten its way to it.
    STREAM_BEGINS = 100.0, "m²", Unchecked, "Montgomery and Dietrich 1989 and 1992, 25 to 4,000 m² under grass and scrub";
    /// What falls on a point's own ground does not run off in one stream but down hillsides, in brooks that gather no more than this. So the ground between two rivers is eaten from its edges, at the pace of a cliff that draws back: a kilometre and a half in a million years in shale, some fifty metres in granite.
    HILLSIDE_KM2 = 2.0, "km²", Unchecked, "cliffs of the Colorado Plateau draw back by 0.5 to 7 km in a million years, Schmidt 1989, those of the Drakensberg by 50 to 100 m, Fleming and others 1999";
    /// Rain dissolves so much of ordinary rock and of limestone, for each metre of water that runs off, and washes the finest of it away where no stream runs.
    MELTS = 20.0, "m in a million years a m", Unchecked, "Gaillardet and others 1999 and Summerfield and Hulton 1994: 2 to 10 m in a million years from the large basins of the world";
    LIME_MELTS = 85.0, "m in a million years a m", WorkedOut, "0.22 kg of lime in a cubic metre of spring water, over 2,600 kg";
    /// Share of its load that a river lays down where its bed is below grade.
    LAYS = 0.85, "share", Chosen, "the finest mud goes on to the sea";
    /// Share of what reaches a lake that stays in it.
    LAKE_KEEPS = 0.95, "share", Unchecked, "trap efficiency, Brune 1953";
    /// A gorge is no narrower than this from rim to rim, however hard its rock. Ground that a point stands for beyond that is eaten from the gorge's sides.
    GORGE_KM = 0.7, "km", Unchecked, "Verdon, Tarn, Vikos and the gorge of the Rhine at the Loreley, 0.4 to 1.5 km";
    /// How much of a large river's water works on the valley sides it wanders against.
    WANDERS = 0.02, "share", Chosen, "valleys are wide where a large river runs over soft rock";
}

/// Seconds in a year.
pub(super) const YEAR_S: f64 = 31_536_000.0;

/// How a rock behaves, from how readily it wears beside shale: the pace at which it is
/// cut, the slope at which a small brook in it comes to rest, the slope at which it slides,
/// and the slope below which a small brook does not cut it at all.
/// A hard rock leaves coarse blocks in its rivers, so those rest at a steeper grade.
pub(crate) fn behaves(wears: f64, pace: f64) -> (f32, f32, f32, f32) {
    let wears = wears.max(0.005);
    let hard = 1.0 / maths::sqrt(wears);
    // One in loose ground, twice that in granite.
    let steep = GRADE.value * (1.0 + hard) / (1.0 + 1.0 / maths::sqrt(LOOSE_WEARS.value));
    let stands = 0.25 + 0.2 * hard;
    let quick = if wears < 1.0 { maths::pow(wears, HARD_HOLDS.value) } else { wears };
    // The slopes were measured in sandy, middling rock.
    let holds = maths::sqrt(STREAM_BEGINS.value / 1.0e6) * (1.0 + hard) / 2.5;
    ((CUTS_SHALE.value * pace * quick) as f32, steep as f32, stands as f32, holds as f32)
}

/// What stays the same for all rivers of the planet through one step.
#[derive(Clone, Copy)]
pub(crate) struct Rivers {
    /// Million years.
    pub step: f64,
    pub loose_quick: f64,
    pub loose_steep: f64,
    pub loose_stands: f64,
    /// The settings of river load and of wandering, beside 1.
    pub load: f64,
    pub wander: f64,
}

impl Rivers {
    pub fn of(step: f64, pace: f64, load: f64, wander: f64) -> Rivers {
        let (quick, steep, stands, _) = behaves(LOOSE_WEARS.value, pace);
        Rivers { step, loose_quick: quick as f64, loose_steep: steep as f64, loose_stands: stands as f64, load, wander }
    }
    /// Share of its load a river can lay down in one place. At a load of nought all of it
    /// goes to the sea and valleys keep floors of bare rock.
    fn lays(&self) -> f64 {
        1.0 - maths::exp(self.load * maths::ln(1.0 - LAYS.value))
    }
}

impl Cell {
    /// Rests at this height of ground above the river: brooks too small to cut hold it.
    fn rests(&self) -> f64 { 0.25 * self.holds as f64 / maths::sqrt(HILLSIDE_KM2.value) * maths::sqrt(self.km2 as f64) * 1000.0 }

    /// What the new bed of the river does to the ground beside it. A river that cuts takes
    /// the width of its gorge down with it, and the gorge's sides draw back; one that lays
    /// down fills its gorge first.
    fn lies(&mut self) {
        // Rain takes what it dissolves from all of the ground alike.
        let ground = self.ground - self.melted;
        let dug = self.before - self.melted - self.now;
        if self.wide >= 1.0 && self.ground <= self.before {
            self.mean = self.now;
        } else if dug < 0.0 {
            self.mean = (ground - dug * self.wide).max(self.now);
        } else {
            let mean = ground - dug * self.wide;
            self.mean = (mean - self.sides * (mean - self.now - self.rests()).max(0.0)).max(self.now);
        }
    }

    /// Asked once the water is known: how wide the river's own valley is.
    fn widens(&mut self, step: f64) {
        let wide_km = maths::sqrt(self.km2 as f64);
        // A point without a river from above has only its own brooks, and those are reckoned
        // over all of its ground already.
        if self.above_km2 <= 1.01 * self.km2 as f64 {
            (self.wide, self.sides) = (1.0, 1.0);
            return;
        }
        let deep_km = (self.ground - self.before).max(0.0) / 1000.0;
        let floor_km = super::LOOPS_WIDE.value * crate::rivers::WIDE_M.value * maths::sqrt(self.water.max(0.0)) / 1000.0;
        self.wide = ((GORGE_KM.value + 2.0 * deep_km / self.stands.max(0.1) as f64 + floor_km) / wide_km).min(1.0);
        // Both sides draw back at the pace of a cliff.
        let back_km = self.quick as f64 * maths::sqrt(HILLSIDE_KM2.value) * (1.0 - self.sinks as f64) * step;
        self.sides = 1.0 - maths::exp(-2.0 * back_km / wide_km);
    }
}

/// Whole catchments, worked on by one hand.
pub(crate) struct Valley<'a> {
    pub cells: &'a mut [Cell],
    pub basins: &'a mut [Basin],
}

/// Parts all cells and hollows so that each stretch can be worked on by itself.
pub(crate) fn valleys<'a>(cells: &'a mut [Cell], basins: &'a mut [Basin], stretches: &[Stretch]) -> Vec<Valley<'a>> {
    let cells = part(cells, stretches.iter().map(|s| s.cells.clone()));
    let basins = part(basins, stretches.iter().map(|s| s.pools.clone()));
    cells.into_iter().zip(basins).map(|(cells, basins)| Valley { cells, basins }).collect()
}

/// Gives every cell and hollow its place within its stretch. The rest is for the caller
/// to fill in.
pub(crate) fn lay_out(drains: &Drains, stretches: &[Stretch]) -> (Vec<Cell>, Vec<Basin>) {
    let mut cells = vec![Cell { to: NONE, pool: NONE, spills: NONE, ..Cell::default() }; drains.order.len()];
    let mut basins = vec![Basin { mouth: NONE, floor: f64::MAX, ..Basin::default() }; drains.pools.len()];
    for s in stretches {
        let (first, first_pool) = (s.cells.start as u32, s.pools.start as u32);
        for i in s.cells.clone() {
            let p = drains.order[i];
            let next = drains.at[drains.down[p as usize] as usize];
            let c = &mut cells[i];
            c.at = p;
            // The foot of a catchment that ends in itself has no next one either.
            c.to = if next == NONE || next == i as u32 { NONE } else { next - first };
            c.pool = if drains.pool[i] == NONE { NONE } else { drains.pool[i] - first_pool };
        }
        for k in s.pools.clone() {
            let pool = drains.pools[k];
            basins[k].level = pool.level;
            if pool.mouth != NONE {
                basins[k].mouth = pool.mouth - first;
                cells[pool.mouth as usize].spills = k as u32 - first_pool;
            }
        }
    }
    (cells, basins)
}

impl Valley<'_> {
    /// Does a cell pass what it has into the hollow it lies in, and not to the next cell?
    /// True for the last cells before the rim.
    fn last_in_pool(&self, i: usize) -> bool {
        let c = &self.cells[i];
        c.pool != NONE && (c.to == NONE || self.cells[c.to as usize].pool != c.pool)
    }

    /// Follows the rain down: how much water passes each cell and from how much ground,
    /// and which hollows run over.
    pub fn gather(&mut self, wander: f64, step: f64) {
        for c in self.cells.iter_mut() {
            (c.water, c.hidden, c.above_km2) = (0.0, 0.0, 0.0);
            if c.pool != NONE {
                let b = &mut self.basins[c.pool as usize];
                b.wants += c.loses as f64;
                b.floor = b.floor.min(c.before);
                b.room += (b.level - c.before).max(0.0) * c.km2 as f64;
            }
        }
        for i in (0..self.cells.len()).rev() {
            // A hollow has heard from every cell above it before the list comes to its
            // mouth, because the mouth stands before all of them.
            if self.cells[i].spills != NONE {
                let b = self.basins[self.cells[i].spills as usize];
                if !b.is_shut() {
                    self.cells[i].water += b.comes - b.wants;
                    self.cells[i].above_km2 += b.above_km2;
                }
            }
            let last = self.last_in_pool(i);
            let c = &mut self.cells[i];
            if c.pool == NONE {
                c.water += c.runs as f64;
            }
            // What sank into limestone comes out again in springs where other rock begins.
            if c.sinks > 0.0 && c.pool == NONE { c.hidden += (c.runs * c.sinks) as f64 } else { c.hidden = 0.0 }
            c.above_km2 += c.km2 as f64;
            let (water, hidden, km2, to, pool) = (c.water, c.hidden, c.above_km2, c.to, c.pool);
            if last {
                let b = &mut self.basins[pool as usize];
                b.comes += water;
                b.above_km2 += km2;
            } else if to != NONE {
                let next = &mut self.cells[to as usize];
                next.water += water;
                next.hidden += hidden;
                next.above_km2 += km2;
            }
        }
        let ordinary = |water: f64| water * YEAR_S / ORDINARY_RUNOFF_M.value;
        for i in 0..self.cells.len() {
            let c = self.cells[i];
            // In dry country little water runs, and high plains stay.
            let own_km2 = c.km2 as f64;
            let own = ordinary((c.runs * (1.0 - c.sinks)) as f64);
            let mut m2 = (ordinary(c.water - c.hidden) - own).max(0.0) + own * (HILLSIDE_KM2.value / own_km2).min(1.0) + 1.0e4;
            if c.to != NONE && c.pool == NONE {
                m2 += ordinary(self.cells[c.to as usize].water) * (WANDERS.value * wander).min(0.5);
            }
            self.cells[i].widens(step);
            self.cells[i].root = maths::sqrt(m2);
            self.cells[i].gentle = maths::pow(m2 / 1.0e6, -GRADE_FALLS.value);
            self.cells[i].brook = 1.0 / maths::sqrt((c.above_km2 - own_km2).max(0.0) + (0.25 * own_km2).max(HILLSIDE_KM2.value));
        }
    }

    /// The height of the water in a hollow: its rim as the outlet has been cut so far, or
    /// lower where the sun keeps it from filling.
    fn water_in(&self, pool: u32) -> f64 {
        let b = &self.basins[pool as usize];
        let rim = if b.mouth == NONE { b.level } else { self.cells[b.mouth as usize].now };
        b.floor + (rim - b.floor).max(0.0) * b.full()
    }

    /// The height that a cell's water comes down to.
    fn base_of(&self, i: usize) -> f64 {
        let c = &self.cells[i];
        if c.to == NONE {
            return c.base;
        }
        let next = &self.cells[c.to as usize];
        if next.pool == NONE {
            return next.now;
        }
        next.now.max(self.water_in(next.pool))
    }

    /// From the sea upward: the new height of every bed.
    pub fn cut(&mut self, r: &Rivers) {
        let lays = r.lays();
        for i in 0..self.cells.len() {
            let c = self.cells[i];
            // Under still water nothing is cut. But the floor of a lake that has been lifted
            // out of the water, or left dry by an outlet cut deeper, is a river bed again.
            let still = c.pool != NONE && (self.basins[c.pool as usize].is_shut() || c.before <= self.water_in(c.pool));
            self.cells[i].melted = 0.0;
            if c.asleep || still {
                self.cells[i].now = c.before;
                self.cells[i].mean = c.ground;
                continue;
            }
            let base = self.base_of(i);
            let far = c.far_m as f64;
            // A river with much to carry rests at a steeper slope. The load is taken as
            // metres worn off the ground above in a million years.
            let load = c.load / (c.above_km2 * r.step).max(1e-9);
            let loose_grade = base + far * (r.loose_steep * c.gentle + r.load * load / (r.loose_quick * c.root)).min(FANS_LEAN.value);
            let mut now: f64;
            if c.before > loose_grade {
                let f = r.loose_quick * c.root * c.works * r.step / far;
                now = (c.before + f * loose_grade) / (1.0 + f);
                if now < c.bed {
                    // Down on the solid rock, with what is left of the time.
                    let top = c.bed.min(c.before);
                    let used = ((c.before - top) / (c.before - now).max(1e-9)).clamp(0.0, 1.0);
                    let rests = (c.steep as f64).max(r.loose_steep) * c.gentle;
                    let grade = base + far * rests.max(c.holds as f64 * c.brook);
                    now = if top > grade {
                        let f = c.quick as f64 * c.root * c.works * r.step * (1.0 - used) / far;
                        (top + f * grade) / (1.0 + f)
                    } else {
                        top
                    };
                }
                // What stands too steep comes down by itself.
                if now > c.bed {
                    now = now.min((base + far * r.loose_stands).max(c.bed));
                }
                now = now.min(base + far * c.stands as f64);
                // Rain takes solid rock away dissolved wherever its water can leave.
                if now <= c.bed && c.melts > 0.0 {
                    let melted = (c.melts as f64).min(now - base - far * r.loose_steep * c.gentle).max(0.0);
                    now -= melted;
                    self.cells[i].melted = melted;
                }
            } else if c.pool != NONE {
                now = c.before;
            } else {
                now = c.before + (loose_grade - c.before).min(c.load * lays / (c.km2 as f64 * c.wide));
            }
            self.cells[i].now = now;
            self.cells[i].lies();
        }
    }

    /// From the ridges down: what was cut away travels, and is laid where the bed is below
    /// grade and in the hollows, as far as there is any. With `plains`, rivers also give
    /// to the low ground beside them, which is asked for in `thirst`.
    pub fn carry(&mut self, r: &Rivers, plains: bool) {
        let lays = r.lays();
        for c in self.cells.iter_mut() {
            (c.load, c.leaves, c.quenched) = (0.0, 0.0, 0.0);
        }
        for b in self.basins.iter_mut() {
            (b.load, b.laid) = (0.0, 0.0);
        }
        for i in (0..self.cells.len()).rev() {
            if self.cells[i].spills != NONE {
                let b = &mut self.basins[self.cells[i].spills as usize];
                b.laid = (b.load * LAKE_KEEPS.value * lays.min(1.0)).min(b.room);
                self.cells[i].load += b.load - b.laid;
            }
            let last = self.last_in_pool(i);
            let c = &mut self.cells[i];
            let km2 = c.km2 as f64;
            if c.now > c.before {
                c.now = c.now.min(c.before + c.load * lays / (km2 * c.wide));
                c.lies();
            }
            let mut goes_on = (c.load + (c.ground - c.mean - c.melted) * km2).max(0.0);
            if plains && c.thirst > 0.0 && goes_on > 0.0 {
                let gives = c.thirst.min(goes_on * lays);
                c.quenched = gives / c.thirst;
                goes_on -= gives;
            }
            let (to, pool) = (c.to, c.pool);
            if last {
                self.basins[pool as usize].load += goes_on;
                // A hollow that runs straight into an end has no mouth to be asked at.
                if self.basins[pool as usize].mouth == NONE {
                    let b = &mut self.basins[pool as usize];
                    b.laid += goes_on.min(b.room - b.laid).max(0.0);
                }
            } else if to == NONE {
                self.cells[i].leaves = goes_on;
            } else {
                self.cells[to as usize].load += goes_on;
            }
        }
    }
}
