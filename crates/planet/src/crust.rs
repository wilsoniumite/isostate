//! The crust in one age: plates slide, floor sinks and is born, land crumples and tears,
//! and all of it floats on what is below.
//!
//! Rock is lighter than what it lies on, so thick crust stands high. A range is crust that
//! was pushed together. Its rivers take the top off, the rest floats up again, and only
//! when the crust is back to its usual thickness does the range stay low. That is the
//! whole reason why old ranges are low and young ones high; nothing here knows of age.

pub(crate) mod edges;
mod fires;
pub(crate) mod plates;

use crate::Net;
use crate::net::arrow::*;
use crate::net::carry::{Carry, corners};
use crate::net::grain::Grain;
use crate::net::spread::{even_out, nearness, patches};
use crate::net::{LOT, strew};
use crate::place::east_north;
use crate::work::{Marks, Work};
use base::*;
use edges::{Deed, hill};
use fires::Spot;
use plates::{Claim, NOBODY, NONE, Plate};
use rayon::prelude::*;
use std::sync::Arc;

base::givens! { pub(crate) GIVENS:
    /// Million years in an age.
    AGE_MY = 50.0, "million years", Read, "design page 3";
    /// How far a plate turns in a million years. Five centimetres a year on the Earth; what is kept on a small ball is the angle, so continents part and meet as often as ours did.
    PLATE_TURNS = 0.0078, "radians a million years", WorkedOut, "50 km a million years on a radius of 6,371";
    /// How much higher a kilometre more of crust floats: one less the ratio of its weight to that of the rock below.
    FLOATS = 150.0, "m a km", WorkedOut, "2,800 over 3,300 kg a cubic metre";
    /// Crust of this thickness stands at this height above the sea of the first age.
    USUAL_CRUST = 36.0, "km", Unchecked, "Turcotte and Schubert, Geodynamics";
    USUAL_HEIGHT = 350.0, "m", Unchecked, "Turcotte and Schubert, Geodynamics";
    FLOOR_CRUST = 7.0, "km", Unchecked, "Turcotte and Schubert, Geodynamics";
    /// Depth of newborn floor, how much deeper cold floor lies, and how long it takes to cool.
    FLOOR_NEW = -2550.0, "m", Unchecked, "Parsons and Sclater 1977";
    FLOOR_SINKS = 2900.0, "m", Unchecked, "Parsons and Sclater 1977";
    FLOOR_COOLS = 70.0, "million years", Unchecked, "Parsons and Sclater 1977";
    /// Crust thicker than this is too warm at its foot to hold itself up and flows out to the sides, which makes high plains of what would be peaks.
    CRUST_FLOWS = 60.0, "km", Unchecked, "Tibet and the Altiplano stand on 65 to 70";
    /// How long the root of a range goes on lifting it. In the cold and under the weight its rock turns as heavy as what lies below, and an old range is not lifted again for all that is worn off it.
    ROOT_LASTS = 180.0, "million years", Unchecked, "Fischer 2002: the roots of old ranges carry a quarter of what those of young ones do";
    /// How far it flows in an age.
    FLOWS_FAR = 30.0, "km", Chosen, "some hundred kilometres under the east of Tibet, Clark and Royden 2000; drawn in with the ranges";
    /// Slow swelling and sinking of what lies below the plates, which drowns the middle of a continent at one time and lifts it at another: the most that it lifts or lowers a place.
    SWELL = 500.0, "m", Unchecked, "a kilometre up and down over the oceans, Hoggard, White and Al-Attar 2016; some hundred metres less under the lands, Flament, Gurnis and Müller 2013";
    /// It is another swell after so long. Within an age most places have gone up and down once.
    SWELLS_LAST = 15.0, "million years", Unchecked, "the south of Africa, Angola, Madagascar and the Colorado Plateau rose by 500 to 1,500 m in 10 to 30 million years, Roberts and White 2010";
    /// The cold keel below an old land is heavy in one place and light in another, and stays so while the land drifts. The light parts are worn to their hard roots and stand as shields, the heavy ones go under again and again and fill with soft rock. The most that it lifts or lowers a place.
    KEELS = 500.0, "m", Unchecked, "Sloss 1988: the basins of Michigan, Illinois and Williston sank beside the same domes for 500 million years; Artemieva 2007 for what the keels weigh";
    /// The dome over a fire from far below, which stands as long as the fire burns: how high, and how far out it reaches.
    DOME = 1100.0, "m", Unchecked, "Ethiopia, Yellowstone, Hawaii and the Hoggar stand on domes of 1,000 to 2,000 m, Sleep 1990";
    DOME_WIDE = 95.0, "km", Chosen, "500 to 1,000 on the Earth, drawn in with the plates";
    /// Behind an arc the stirred, wet rock below the plate stays hot far inland, and hot rock is light: so high the land stands on it.
    HEAT_LIFTS = 1000.0, "m", Unchecked, "Hyndman and Currie 2011: why the west of North America stands high on thin crust";
    /// How long that heat lasts once no floor sinks there any more.
    HEAT_LASTS = 150.0, "million years", Unchecked, "Currie and Hyndman 2006: gone after some three hundred";
    /// Over what distance the crust holds a load up together with its surroundings.
    HOLDS_TOGETHER = 22.0, "km", Chosen, "60 to 200 on the Earth, drawn in with the plates";
    /// Crust thinner than this is no hindrance: it goes down with the floor it hangs on. Only thicker crust floats well enough to stop a plate and to crumple.
    STOPS_PLATES = 22.0, "km", Unchecked, "Cloos 1993: continents and arcs jam a trench from 15 to 20 km of crust on";
    /// Where one land has gone under another, this much of its crust stays there. The rest is squeezed out along the seam or sinks.
    LOWER_STAYS = 0.7, "share", Unchecked, "between a half, Ingalls and others 2016 for India, and nearly all of it in the Alps and the Appalachians";
    /// Crust pulled thinner than this tears, and floor is born in the gap.
    CRUST_TEARS = 13.0, "km", Unchecked, "the outer margins of the Atlantic before the first floor, Whitmarsh and others 2001";
    /// How far the torn ground reaches out from a rim: as much rock lies in it as the stretching took out of the rim behind it.
    TORN_REACHES = 7.0, "km", WorkedOut, "half of 36 km over the width of a rift, spread out 18 km thick";
    /// Share of a bend or a volcano still held up after an age.
    BEND_STAYS = 0.55, "share", Chosen, "old volcanoes sink under their reefs within two to three ages";
}

/// Steps in an age. A plate goes some seventeen kilometres in each.
pub(crate) const STEPS: usize = 8;

pub(crate) struct Crust {
    chance: Chance,
    plates: Vec<Plate>,
    /// Pairs that have run into each other and stopped.
    stuck: Vec<(u8, u8)>,
    /// A sparser net, for what the crust carries together with its surroundings.
    wide: Net,
    to_wide: Carry,
    wide_rounds: usize,
    /// Metres that the stiff crust is held above or below where it would float.
    bent: Vec<f64>,
    /// Metres that this age's own thickening and bending ask for.
    fresh: Vec<f64>,
    /// How hard the rock at each point was ever folded; 1 in the heart of a range.
    pub fold: Vec<f32>,
    pub old_land: Vec<u8>,
    /// What lies below lifts a place by so many metres now, and will by the end of the
    /// stretch the rivers are at.
    swell: Vec<f64>,
    swell_next: Vec<f64>,
    /// How much each piece of old land is lifted or lowered by the weight of its keel.
    keel: Vec<f64>,
    /// How hot it is below each piece of land, 0 to 1.
    warm: Vec<f64>,
}

/// How a piece of crust fares where plates meet. The higher rides over the lower.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Floats { Floor, ThinLand, Land }

impl Floats {
    fn of(land: bool, crust_km: f64) -> Floats {
        if !land { Floats::Floor } else if crust_km < STOPS_PLATES.value { Floats::ThinLand } else { Floats::Land }
    }
}

/// What an age of plates did, at each point as it lies at the end, for whoever lays rock
/// and ore.
pub(crate) struct Deeds {
    /// Which point of the net it was when the age began; `NONE` for newborn floor.
    pub from: Vec<u32>,
    pub at: Vec<Deed>,
    /// Metres of lava from fires that stay while plates pass.
    pub lava: Vec<f32>,
    pub said: Vec<Said>,
}

/// The ball in the middle of an age.
pub(crate) struct Scene {
    pub height: Vec<f32>,
    pub plate: Vec<u8>,
}

/// Reads a list by where each point came from. Newborn points get `new`.
pub(crate) fn follow<T: Clone + Send + Sync>(from: &[u32], old: &[T], new: T) -> Vec<T> {
    from.par_iter().with_min_len(LOT).map(|q| if *q == NONE { new.clone() } else { old[*q as usize].clone() }).collect()
}

/// The value that a given share of the ball's area lies above.
pub(crate) fn height_above_which(net: &Net, values: &[f64], share: f64) -> f64 {
    let mut order: Vec<u32> = (0..values.len() as u32).collect();
    order.par_sort_unstable_by(|a, b| values[*b as usize].total_cmp(&values[*a as usize]).then(a.cmp(b)));
    let all: f64 = net.area_km2.iter().map(|a| *a as f64).sum();
    let mut sum = 0.0;
    for p in &order {
        sum += net.area_km2[*p as usize] as f64;
        if sum >= share * all { return values[*p as usize]; }
    }
    order.last().map_or(0.0, |p| values[*p as usize])
}

impl Crust {
    /// The first land: one ragged continent or two, on the first plates.
    pub fn begin(work: &mut Work) -> Crust {
        let s = work.settings.clone();
        let net = work.net.clone();
        let n = net.len();
        let chance = work.chance.why("crust");
        let count = s.supercontinents.unwrap_or_else(|| 1 + chance.why("one or two").happens(0.4) as u32).clamp(1, 2) as usize;

        let luck = chance.why("first land");
        let place = |i: i64| {
            let z = luck.nth(i).nth(1).between(-0.6, 0.6);
            let lon = luck.nth(i).nth(2).between(0.0, maths::TAU);
            let c = (1.0 - z * z).sqrt();
            [c * maths::cos(lon), c * maths::sin(lon), z]
        };
        let one = place(0);
        // The second lies across the ball, not quite opposite.
        let two = unit(add(times(one, -1.0), times(place(1), 0.6)));
        let middles = [one, two];
        let round_km = maths::acos(1.0 - 2.0 * (s.continents / count as f64).min(1.0));
        let coast = Grain::new(luck.why("coast"));
        let score: Vec<f64> = (0..n)
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                let at = net.arrow(p);
                let near = middles[..count].iter().map(|m| 1.0 - round(at, *m) / round_km).fold(f64::NEG_INFINITY, f64::max);
                near + 0.42 * coast.heap(times(at, 2.3), 7, 0.58)
            })
            .collect();
        // The setting is the share of thick crust. The thin rim comes on top of it: the crust
        // thickens inward over 0.09 of the score, and half of that way is rim.
        let thick = height_above_which(&net, &score, s.continents);
        let shore = thick - 0.045;
        let hills = Grain::new(luck.why("hills"));
        let floor = Grain::new(luck.why("floor"));
        work.land_crust = score.iter().map(|v| *v >= shore).collect();
        work.crust_km = (0..n)
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                if score[p] < shore { return FLOOR_CRUST.value; }
                let at = times(net.arrow(p), 5.0);
                let inland = maths::ease(0.0, 0.09, score[p] - shore);
                maths::lerp(22.0, USUAL_CRUST.value + 0.8 + 2.6 * hills.heap(at, 6, 0.55), inland)
            })
            .collect();
        work.crust_age = (0..n)
            .map(|p| if work.land_crust[p] { 3000.0 } else { (90.0 + 75.0 * floor.at(times(net.arrow(p), 3.0))).max(5.0) as f32 })
            .collect();

        let (plates, plate) = plates::first(&net, s.plates as usize, chance.why("first plates"));
        work.plate = plate;

        // Three times as far between points is near enough for what bends together.
        let spacing = net.spacing_km(s.radius_km);
        let wide = strew(s.radius_km, spacing * 3.2, chance.why("wide net"));
        let to_wide = Carry::between(&wide, &net);
        // Evening out once moves things by about two thirds of a spacing.
        let once = 0.65 * wide.spacing_km(s.radius_km);
        let wide_rounds = ((HOLDS_TOGETHER.value / once) * (HOLDS_TOGETHER.value / once) + 0.5) as usize;

        let mut crust = Crust {
            chance,
            plates,
            stuck: Vec::new(),
            wide,
            to_wide,
            wide_rounds: wide_rounds.max(1),
            bent: vec![0.0; n],
            fresh: vec![0.0; n],
            fold: vec![0.0; n],
            old_land: vec![0; n],
            swell: vec![0.0; n],
            swell_next: vec![0.0; n],
            keel: vec![0.0; n],
            warm: vec![0.0; n],
        };
        let keels = Grain::new(luck.why("keels"));
        crust.keel = (0..n).map(|p| if work.land_crust[p] { KEELS.value * keels.heap(times(net.arrow(p), s.radius_km / 130.0), 3, 0.5) } else { 0.0 }).collect();
        crust.swell = crust.swells(&net, &s, 0.0);
        crust.swell_next = crust.swell.clone();
        work.height = (0..n).map(|p| crust.floats(work, p)).collect();
        crust
    }

    /// Another number for the planet from here on: other fires, other drifting. What is
    /// already there stays.
    pub fn aims_from(&mut self, chance: Chance) { self.chance = chance.why("crust"); }

    /// Where a point would lie if nothing wore it and nothing held it.
    fn floats(&self, work: &Work, p: usize) -> f64 {
        floating(work.crust_km[p], work.land_crust[p], work.crust_age[p] as f64) + self.keel[p] + HEAT_LIFTS.value * self.warm[p] + self.bent[p] + self.swell[p]
    }

    /// What lifts each place from below, so many million years after the first age began.
    /// One swell passes into the next without a halt, and the plates slide over them. This
    /// is what keeps high ground on old and quiet lands: it comes faster than rivers in
    /// hard rock can follow, and it does not end where an age does.
    fn swells(&self, net: &Net, s: &crate::Settings, million_years: f64) -> Vec<f64> {
        let at = (million_years / SWELLS_LAST.value).max(0.0);
        let (from, turn) = (at.floor(), (at - at.floor()) * maths::PI / 2.0);
        let (old, new) = (maths::cos(turn), maths::sin(turn));
        let grain = |i: f64| Grain::new(self.chance.why("swell").nth(i as i64));
        let (a, b) = (grain(from), grain(from + 1.0));
        let domes = self.domes(s, million_years);
        (0..net.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| {
                let at = net.arrow(p);
                let km = times(at, s.radius_km / 210.0);
                let dome: f64 = domes.iter().map(|(place, high)| high * hill(round(at, *place) * s.radius_km / DOME_WIDE.value)).sum();
                SWELL.value * (old * a.heap(km, 3, 0.55) + new * b.heap(km, 3, 0.55)) + dome
            })
            .collect()
    }

    /// Evens something out over the distance on which the crust acts as one.
    fn together(&self, net: &Net, values: &[f64]) -> Vec<f64> {
        let sparse = self.to_wide.mean(net, values, &vec![0.0; self.wide.len()]);
        self.to_wide.blend(&self.wide, net, &even_out(&self.wide, sparse, self.wide_rounds))
    }

    /// What a thing comes to in the wide surroundings of each point.
    pub fn surroundings(&self, net: &Net, values: &[f64]) -> Vec<f64> { self.together(net, values) }

    /// The breath of the whole ball: above nought land is driven apart, below it gathers.
    fn breath(&self, age: usize) -> f64 {
        let round = self.chance.why("breath").between(5.0, 8.5);
        maths::cos(maths::TAU * (age as f64 + 0.4) / round)
    }

    /// Joins what has met, breaks what is too large, and gives every plate its aim.
    fn arrange(&mut self, work: &mut Work, speed: f64, said: &mut Vec<Said>) {
        let net = work.net.clone();
        let (age, wanted) = (work.age, work.settings.plates as usize);
        plates::measure(&mut self.plates, &net, &work.plate, &work.land_crust, &work.crust_age);
        for (a, b) in std::mem::take(&mut self.stuck) {
            let (a, b) = (a as usize, b as usize);
            if !self.plates[a].alive() || !self.plates[b].alive() { continue; }
            let (small, large) = if self.plates[a].area_km2 < self.plates[b].area_km2 { (a, b) } else { (b, a) };
            plates::join(&mut self.plates, &mut work.plate, small, large);
            plates::measure(&mut self.plates, &net, &work.plate, &work.land_crust, &work.crust_age);
        }
        let breath = self.breath(age);
        let ball: f64 = self.plates.iter().map(|k| k.area_km2).sum();
        let mut broken = false;
        for _ in 0..wanted.max(4) {
            // Splinters do not count as plates.
            let live = self.plates.iter().filter(|k| k.area_km2 > 0.004 * ball).count();
            let all_land: f64 = self.plates.iter().map(|k| k.land_km2).sum();
            let weight = |k: &Plate| k.land_km2 + 0.2 * k.area_km2;
            let Some(big) = (0..self.plates.len())
                .filter(|k| self.plates[*k].alive())
                .max_by(|a, b| weight(&self.plates[*a]).total_cmp(&weight(&self.plates[*b])).then(b.cmp(a)))
            else { break };
            // Heat gathers under a great land until it breaks, even when there are plates
            // enough.
            let gathered = !broken && breath > 0.2 && live < wanted + wanted / 4 && self.plates[big].land_km2 > 0.45 * all_land;
            if live >= wanted && !gathered { break; }
            let with_land = self.plates[big].land_km2 > 0.25 * self.plates[big].area_km2;
            let chance = self.chance.nth(age as i64);
            if plates::part(&mut self.plates, &net, &mut work.plate, &work.land_crust, big, speed * 0.6, chance).is_none() { break; }
            broken |= live >= wanted;
            if with_land && said.is_empty() { said.push(Said::new("planet.happens.part")); }
            plates::measure(&mut self.plates, &net, &work.plate, &work.land_crust, &work.crust_age);
        }
        plates::drive(&mut self.plates, breath, speed, age, self.chance.why("drive"));
    }

    /// One age of sliding. Leaves the crust where it ends up, with the heights it had
    /// before; how much it rises from there is told by [`Crust::rises`], so that rivers
    /// can cut while it does.
    pub fn slide(&mut self, work: &mut Work, see: &mut dyn FnMut(Scene)) -> Deeds {
        let s = work.settings.clone();
        let (net, age, n) = (work.net.clone(), work.age, work.net.len());
        let speed = PLATE_TURNS.value * s.plate_speed;
        let years = AGE_MY.value / STEPS as f64;
        let spacing = net.spacing_km(s.radius_km);
        let mut said = Vec::new();
        self.arrange(work, speed, &mut said);
        let rank = plates::ranks(&self.plates);
        let grain = Grain::new(self.chance.why("belts").nth(age as i64));

        let floats: Vec<Floats> = (0..n).map(|p| Floats::of(work.land_crust[p], work.crust_km[p])).collect();

        let mut deeds = vec![Deed::default(); n];
        self.failed_rifts(work, &mut deeds);
        let mut spots: Vec<Spot> = Vec::new();
        // Who owned what, and what lay open, after each step: tells how old new floor is.
        let mut opened: Vec<(Vec<Turn>, Vec<bool>)> = Vec::new();
        let mut end: Option<(Vec<Claim>, Vec<u8>, Vec<u32>, Vec<f32>)> = None;

        for step in 0..STEPS {
            for k in self.plates.iter_mut() { k.turned = k.turned.then(&Turn::round(times(k.spin, years))); }
            let claims = plates::claims(&net, &self.plates, &work.plate, &floats, &rank);
            let (owner, beside, open_km) = adopt(&net, s.radius_km, &claims);
            let rims = edges::edges(&net, &self.plates, &claims, &owner, &floats, &rank, s.radius_km);
            edges::work(
                &edges::Step {
                    net: &net,
                    radius_km: s.radius_km,
                    plates: &self.plates,
                    plate: &work.plate,
                    land: &work.land_crust,
                    owner: &owner,
                    edges: &rims,
                    years,
                    last: step + 1 == STEPS,
                    stiff: s.stiff_crust,
                    islands: s.islands,
                    grain,
                },
                &mut deeds,
            );
            let touch = edges::push_and_pull(&mut self.plates, &rims, &net, spacing, speed, years);
            self.fires(work, &owner, step, &mut spots, &mut said);
            if step + 1 == STEPS {
                for ((a, b), km) in &touch {
                    if *km < 60.0 { continue; }
                    let meet = Said::new("planet.happens.meet");
                    if !said.contains(&meet) { said.push(meet); }
                    let apart = long(sub(self.plates[*a as usize].spin, self.plates[*b as usize].spin));
                    if apart < 0.35 * speed || *km > 180.0 { self.stuck.push((*a, *b)); }
                }
            }
            see(self.scene(work, &claims, &owner, &open_km, &deeds));
            opened.push((self.plates.iter().map(|k| k.turned).collect(), claims.iter().map(|c| c.top == NOBODY).collect()));
            end = Some((claims, owner, beside, open_km));
        }
        let (claims, owner, beside, open_km) = end.expect("an age has steps");
        self.come_to_rest(work, &claims, &owner, &beside, &open_km, &opened, deeds, &spots, said)
    }

    /// Lays everything over to where it is at the end of the age.
    #[allow(clippy::too_many_arguments)]
    fn come_to_rest(
        &mut self, work: &mut Work, claims: &[Claim], owner: &[u8], beside: &[u32], open_km: &[f32],
        opened: &[(Vec<Turn>, Vec<bool>)], old: Vec<Deed>, spots: &[Spot], mut said: Vec<Said>,
    ) -> Deeds {
        let s = work.settings.clone();
        let (net, n, age) = (work.net.clone(), work.net.len(), work.age);
        // The last two ages are what still stands: here the player's hand on young ranges.
        let young = if age + 2 >= s.ages as usize { s.young_ranges } else { 1.0 };
        let from: Vec<u32> = claims.iter().map(|c| c.from).collect();
        let mut deeds = follow(&from, &old, Deed::default());
        let rag = Grain::new(self.chance.why("margin").nth(age as i64));

        // Read between points, among those of the same plate and kind.
        let read = |list: &[f64], x: usize| -> f64 {
            let c = &claims[x];
            let q = c.from as usize;
            let (near, share) = corners(&net, self.plates[c.top as usize].turned.off(net.arrow(x)), q);
            let (mut sum, mut all) = (0.0, 0.0);
            for i in 0..3 {
                let r = near[i] as usize;
                if work.plate[r] == c.top && work.land_crust[r] == work.land_crust[q] {
                    sum += share[i] * list[r];
                    all += share[i];
                }
            }
            if all > 0.05 { sum / all } else { list[q] }
        };
        let lay = |list: &[f64], new: f64| -> Vec<f64> {
            (0..n).into_par_iter().with_min_len(LOT).map(|x| if from[x] == NONE { new } else { read(list, x) }).collect()
        };
        let before = lay(&work.crust_km, FLOOR_CRUST.value);
        let mut height = lay(&work.height, 0.0);
        let bent_before = lay(&self.bent, 0.0);
        let warm_before = lay(&self.warm, 0.0);
        self.keel = lay(&self.keel, 0.0);
        let loose = lay(&work.loose_m, 0.0);
        let mut land: Vec<bool> = from.iter().map(|q| *q != NONE && work.land_crust[*q as usize]).collect();

        // What was gained and lost: by the deeds of the age, and by crust pushed under.
        let mut gained: Vec<f64> = vec![0.0; n];
        for x in 0..n {
            if from[x] == NONE { continue; }
            let d = &mut deeds[x];
            let mut g = d.thick as f64 * young;
            // What has been pulled as thin as it goes is not pulled any thinner.
            if land[x] { g -= 0.75 * (before[x] - CRUST_TEARS.value).max(0.0) * (1.0 - maths::exp(-(d.rift as f64) / edges::STRETCH.value)); }
            let b = claims[x].below_from;
            if b != NONE {
                let under = work.crust_km[b as usize];
                if work.land_crust[b as usize] && land[x] {
                    // Two lands on top of each other.
                    g += LOWER_STAYS.value * under * young;
                    d.fold += 0.4;
                    d.met += 0.4;
                } else {
                    // An island or a high piece of floor is too light to go down, and the
                    // mud that rivers have laid on it is scraped off or melts and comes up
                    // again. So the lands get back what their rivers took.
                    g += LOWER_STAYS.value * (under - FLOOR_CRUST.value).max(0.0);
                    if under > 12.0 { d.scraped += 1.0; }
                }
            }
            gained[x] = g;
        }
        let rounds = ((3.0 * s.stiff_crust * s.stiff_crust + 0.5) as usize).clamp(1, 18);
        let gained = even_out(&net, gained, rounds);
        let mut crust_km: Vec<f64> = (0..n).map(|x| (before[x] + gained[x]).max(5.0)).collect();

        // Newborn ground: torn, thin land at the rim of a land, and floor beyond.
        let mut crust_age: Vec<f32> = vec![0.0; n];
        let ages: Vec<f64> = (0..n)
            .into_par_iter()
            .with_min_len(LOT)
            .map(|x| if from[x] == NONE { self.open_for(&net, owner[x], x, opened) } else { 0.0 })
            .collect();
        let mut torn_km2 = 0.0;
        for x in 0..n {
            if from[x] != NONE {
                let was = work.crust_age[from[x] as usize];
                crust_age[x] = was + AGE_MY.value as f32;
                continue;
            }
            let rim = from[beside[x] as usize];
            let ragged = 1.0 + 0.7 * rag.heap(times(net.arrow(x), s.radius_km / 45.0), 4, 0.55);
            // A rim that an earlier age has already torn has nothing left to give.
            let whole = if rim == NONE { 0.0 } else { maths::ease(CRUST_TEARS.value + 2.0, 30.0, work.crust_km[rim as usize]) };
            let reach = TORN_REACHES.value * ragged.max(0.2) * whole;
            if rim != NONE && work.land_crust[rim as usize] && (open_km[x] as f64) < reach {
                land[x] = true;
                crust_km[x] = maths::lerp(23.0, CRUST_TEARS.value, open_km[x] as f64 / reach);
                deeds[x].rift = edges::STRETCH.value as f32;
                torn_km2 += net.area_km2[x] as f64;
            } else {
                crust_km[x] = FLOOR_CRUST.value;
            }
            crust_age[x] = ages[x] as f32;
        }
        let parts = Said::new("planet.happens.part");
        if torn_km2 > 0.012 * 4.0 * maths::PI * s.radius_km * s.radius_km && !said.contains(&parts) { said.push(parts); }

        // Old roots grow heavy and are counted with what lies below the crust.
        let stays = maths::exp(-AGE_MY.value / ROOT_LASTS.value);
        for x in 0..n {
            if from[x] == NONE || !land[x] { continue; }
            // What this age has added is young.
            let old = (before[x].min(crust_km[x]) - USUAL_CRUST.value).max(0.0);
            crust_km[x] -= old * (1.0 - stays);
        }

        // Too thick a crust is warm and soft at its foot and flows out sideways.
        let holds = USUAL_CRUST.value + (CRUST_FLOWS.value - USUAL_CRUST.value) * young;
        // A round takes it six tenths of the way to the next point, and ways add up as their
        // squares do.
        let once = 0.62 * net.spacing_km(s.radius_km);
        for _ in 0..((FLOWS_FAR.value / once) * (FLOWS_FAR.value / once) + 0.5) as usize {
            if crust_km.iter().all(|km| *km < holds + 0.5) { break; }
            crust_km = (0..n)
                .into_par_iter()
                .with_min_len(LOT)
                .map(|x| {
                    let over = |q: usize| (crust_km[q] - holds).max(0.0);
                    let me = over(x);
                    crust_km[x] + net.around(x).iter().map(|q| 0.13 * (over(*q as usize) - me)).sum::<f64>()
                })
                .collect();
        }

        let lava = self.lava(&net, s.radius_km, owner, &land, spots);
        let bent: Vec<f64> = (0..n)
            .map(|x| BEND_STAYS.value * bent_before[x] + deeds[x].bend as f64 + 0.85 * lava[x] as f64)
            .collect();
        for x in 0..n {
            crust_km[x] += lava[x] as f64 / 1000.0;
            // Islands grown thick and light enough are land for good, and a rim gnawed down
            // to what floor is made of is land no more.
            if crust_km[x] > 21.0 { land[x] = true; }
            if crust_km[x] < 0.5 * (FLOOR_CRUST.value + CRUST_TEARS.value) { land[x] = false; }
        }

        work.crust_km = crust_km;
        work.crust_age = crust_age;
        work.land_crust = land;
        work.loose_m = loose;
        work.plate = owner.to_vec();
        work.iced = follow(&from, &work.iced, 0.0);
        work.gorge_m = follow(&from, &work.gorge_m, 0.0);
        self.fold = follow(&from, &self.fold, 0.0).iter().zip(&deeds).map(|(f, d)| (f + d.fold).min(3.0)).collect();
        // New ground belongs to the land it lies beside.
        self.old_land = (0..n)
            .map(|x| {
                let q = if from[x] == NONE { from[beside[x] as usize] } else { from[x] };
                if q == NONE { 0 } else { self.old_land[q as usize] }
            })
            .collect();
        // Old heat goes, and this age's floor has brought new.
        let keeps = maths::exp(-AGE_MY.value / HEAT_LASTS.value);
        self.warm = (0..n)
            .map(|x| if work.land_crust[x] { 1.0 - (1.0 - keeps * warm_before[x]) * maths::exp(-1.6 * deeds[x].heat as f64) } else { 0.0 })
            .collect();
        self.bent = bent;
        self.fresh = (0..n)
            .map(|x| {
                if from[x] == NONE { return 0.0; }
                FLOATS.value * (work.crust_km[x] - before[x]) + self.bent[x] - bent_before[x] + HEAT_LIFTS.value * (self.warm[x] - warm_before[x])
            })
            .collect();
        for x in 0..n {
            if from[x] == NONE { height[x] = self.floats(work, x); }
        }
        work.height = height;
        for x in 0..n {
            let (d, mut m) = (&deeds[x], Marks::default());
            if d.arc > 0.15 { m.set(Marks::ARC); }
            if d.met > 0.12 { m.set(Marks::COLLISION); }
            if d.rift > 4.0 { m.set(Marks::RIFT); }
            if lava[x] > 60.0 { m.set(Marks::HOTSPOT); }
            if d.scraped > 0.3 && work.land_crust[x] { m.set(Marks::SEA_FLOOR_PUSHED_UP); }
            work.marks[x] = m;
        }
        Deeds { from, at: deeds, lava, said }
    }

    /// Fills `rises` for the next `stretch_my` million years, with `left_my` of the age left,
    /// and gives the heights where all would lie at the end of the age if nobody wore it.
    /// What was thickened rises where it was thickened. What rivers took off floats up
    /// again too, but the crust is stiff and does that over a wide stretch at once, so
    /// valleys stay valleys and the ridges between them go up. What swells from below keeps
    /// its own time.
    pub fn rises(&mut self, work: &mut Work, left_my: f64, stretch_my: f64) -> Vec<f64> {
        let net = work.net.clone();
        let left = (left_my / AGE_MY.value).clamp(0.0, 1.0);
        let out: Vec<f64> = (0..net.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| self.floats(work, p) - work.height[p] - self.fresh[p] * left)
            .collect();
        let slow = self.together(&net, &out);
        let own: Vec<f64> = self.fresh.iter().zip(&slow).map(|(f, s)| f * left + s).collect();
        let ends = (work.age + 1) as f64 * AGE_MY.value;
        let last = self.swells(&net, &work.settings, ends);
        let will = (0..net.len()).map(|p| work.height[p] + own[p] + last[p] - self.swell[p]).collect();
        self.swell_next = if left_my - stretch_my < 1e-6 { last } else { self.swells(&net, &work.settings, ends - left_my + stretch_my) };
        work.rises = (0..net.len()).map(|p| own[p] / left_my.max(1e-6) + (self.swell_next[p] - self.swell[p]) / stretch_my.max(1e-6)).collect();
        will
    }

    /// How far each place goes up or down when so many metres of rock are taken from it or
    /// laid on it (`gained`, on the net of the ages). The stiff crust shares a load over
    /// its wide surroundings, so the ridges beside a valley rise with it.
    pub fn floats_up(&self, net: &Net, land_crust: &[bool], gained: &[f64]) -> Vec<f64> {
        let load: Vec<f64> = gained.iter().zip(land_crust).map(|(g, land)| if *land { -(1.0 - FLOATS.value / 1000.0) * g } else { 0.0 }).collect();
        self.together(net, &load)
    }

    /// The stretch is over.
    pub fn risen(&mut self) { self.swell = self.swell_next.clone(); }

    /// What goes on after the last age: ranges that are rising now rise on, more slowly,
    /// since most of their rise is spent; and what swells from below swells on.
    pub fn rises_on(&self, work: &Work, million_years: f64) -> Vec<f64> {
        let ends = (work.age + 1) as f64 * AGE_MY.value;
        let last = self.swells(&work.net, &work.settings, ends + million_years);
        let was = AGE_MY.value / crate::making::STRETCHES as f64;
        let before = self.swells(&work.net, &work.settings, ends - was);
        (0..work.net.len()).map(|p| 0.5 * (work.rises[p] - (self.swell[p] - before[p]) / was) + (last[p] - self.swell[p]) / million_years).collect()
    }

    /// `metres` of rock went from a point or came to it. (The thickness of the crust was
    /// already changed by whoever moved it.) What stands on sea floor stands there because
    /// the stiff floor holds it up and not because it floats, so it is not given back.
    pub fn held(&mut self, work: &Work, p: usize, metres: f64) {
        if !work.land_crust[p] || self.bent[p] > 300.0 {
            // Mud sinks in as it is laid, by what `wear` takes for it; rock taken from
            // above the water does not rise at all.
            self.bent[p] += metres * if metres < 0.0 { 1.0 - FLOATS.value / 1000.0 } else { 0.25 };
        }
    }

    /// How many million years a piece of new floor has lain open: back through the steps,
    /// riding on its plate, until something else lay there.
    fn open_for(&self, net: &Net, plate: u8, x: usize, opened: &[(Vec<Turn>, Vec<bool>)]) -> f64 {
        let years = AGE_MY.value / STEPS as f64;
        let home = self.plates[plate as usize].turned.off(net.arrow(x));
        let mut near = x;
        let mut steps = 0;
        for (turned, open) in opened.iter().rev().skip(1) {
            near = net.nearest_from(turned[plate as usize].on(home), near);
            if !open[near] { break; }
            steps += 1;
        }
        years * (steps as f64 + 0.5)
    }

    /// What somebody would see who watched from outside.
    fn scene(&self, work: &Work, claims: &[Claim], owner: &[u8], open_km: &[f32], deeds: &[Deed]) -> Scene {
        let height = claims
            .par_iter()
            .enumerate()
            .with_min_len(LOT)
            .map(|(x, c)| {
                if c.top == NOBODY {
                    return (FLOOR_NEW.value - 12.0 * open_km[x].min(40.0) as f64) as f32;
                }
                let d = &deeds[c.from as usize];
                (work.height[c.from as usize] + FLOATS.value * d.thick as f64 - 25.0 * d.rift as f64 + d.bend as f64) as f32
            })
            .collect();
        Scene { height, plate: owner.to_vec() }
    }

    /// Numbers the lands of this age. What lives on them goes its own way from now on, on
    /// each of them, and carries the number to wherever the land drifts.
    pub fn name_lands(&mut self, work: &Work) {
        let net = &work.net;
        // Narrow and shallow seas fall dry now and then and keep nothing apart.
        let (patch, areas) = patches(net, |p| work.land_crust[p] && work.height[p] > work.sea_m - 110.0);
        let mut order: Vec<usize> = (0..areas.len()).collect();
        order.sort_by(|a, b| areas[*b].total_cmp(&areas[*a]).then(a.cmp(b)));
        let all: f64 = areas.iter().sum();
        order.retain(|i| areas[*i] > 0.015 * all);
        order.truncate(8);
        // Which of the eight lists of living things each of them gets is luck.
        let mut names: Vec<u8> = (0..8).collect();
        self.chance.why("old lands").shuffle(&mut names, |i| key_of("old land").and(*i as u64));
        let mut name = vec![u8::MAX; areas.len()];
        for (i, a) in order.iter().enumerate() { name[*a] = names[i]; }
        let named = |p: usize| if patch[p] == u32::MAX { u8::MAX } else { name[patch[p] as usize] };
        let places: Vec<u32> = (0..net.len()).filter(|p| named(*p) != u8::MAX).map(|p| p as u32).collect();
        // Small islands have what the nearest land has, and so has every place at sea.
        let near = nearness(net, work.settings.radius_km, &places, f64::INFINITY, |_, _| true);
        self.old_land = near.iter().map(|q| if q.is_some() { named(places[q.from as usize] as usize) } else { 0 }).collect();
    }
}

/// Crust alone, on what is below it: thick stands high, and floor sinks as it cools.
fn floating(crust_km: f64, land: bool, age: f64) -> f64 {
    if land {
        USUAL_HEIGHT.value + FLOATS.value * (crust_km - USUAL_CRUST.value)
    } else {
        FLOOR_NEW.value - FLOOR_SINKS.value * (1.0 - maths::exp(-age / FLOOR_COOLS.value)) + FLOATS.value * (crust_km - FLOOR_CRUST.value)
    }
}

/// Open floor belongs to the plate whose rim is nearest. Gives every place its owner, the
/// place at the rim it is counted with (itself where a plate lies), and how far that is.
fn adopt(net: &Net, radius_km: f64, claims: &[Claim]) -> (Vec<u8>, Vec<u32>, Vec<f32>) {
    let open = |x: usize| claims[x].top == NOBODY;
    let rim: Vec<u32> = (0..net.len())
        .filter(|x| !open(*x) && net.around(*x).iter().any(|y| open(*y as usize)))
        .map(|x| x as u32)
        .collect();
    let near = nearness(net, radius_km, &rim, f64::INFINITY, |_, y| open(y));
    let mut owner = Vec::with_capacity(net.len());
    let mut beside = Vec::with_capacity(net.len());
    let mut km = Vec::with_capacity(net.len());
    for x in 0..net.len() {
        // The whole ball is never open: some plate has a point nearest to some place.
        let at = if open(x) && near[x].is_some() { rim[near[x].from as usize] } else { x as u32 };
        owner.push(if open(at as usize) { 0 } else { claims[at as usize].top });
        beside.push(at);
        km.push(if at as usize == x { 0.0 } else { near[x].km });
    }
    (owner, beside, km)
}

/// Is the open sea to the west of a place, as far as `reach_km`? Where trade winds blow
/// along such a coast cold water comes up.
pub(crate) fn looks_west(net: &Net, radius_km: f64, p: usize, reach_km: f64, sea: impl Fn(usize) -> bool) -> bool {
    let at = net.arrow(p);
    let (east, _) = east_north(at);
    let mut q = p;
    let mut wet = 0;
    for i in 1..=4 {
        q = net.nearest_from(step(at, times(east, -1.0), reach_km * i as f64 / 4.0 / radius_km), q);
        wet += sea(q) as u32;
    }
    wet >= 3
}

/// The net the ages stand on, for a planet of these settings: four times as far between
/// its points as on the finished one.
pub(crate) fn old_net(radius_km: f64, spacing_km: f64, chance: Chance) -> Arc<Net> {
    // Never so coarse that a range is one point wide, nor so fine that ages take minutes.
    let points = 4.0 * maths::PI * radius_km * radius_km / (0.866 * 16.0 * spacing_km * spacing_km);
    let points = limit::hold("planet.old_net_points", points, 40_000.0, 420_000.0);
    let spacing = (4.0 * maths::PI * radius_km * radius_km / (0.866 * points)).sqrt();
    Arc::new(strew(radius_km, spacing, chance.why("old net")))
}
