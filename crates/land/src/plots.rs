//! Looking for a plot, as somebody would who walks about for a day.
//!
//! They look first where something stood before, since that ground is level and paid for;
//! then along the water, if they need it, or over the ore; then along the streets and here
//! and there round the spot they started from. A promising place is walked round to see whether it is better a
//! little further on. The few best are measured properly. They may miss a better place
//! behind the hill, and so do people.

use crate::given::*;
use crate::{Land, Plot, PlotWant, SiteUse, Waterside, Wet, ask, shapes, work};
use base::geo::Bounds;
use base::*;
use facts::Catalogue;
use rayon::prelude::*;

/// How many places are looked at here and there, how many of the best are walked round
/// and measured, and how many are told.
const PLACES: usize = 40;
const MEASURED: usize = 9;
const TOLD: usize = 6;

/// Metres from a bank to the yards along it, and how far off a yard is still by the water.
const FROM_BANK_M: f64 = 4.0;
const BY_WATER_M: f64 = 3.0 * FROM_BANK_M;

/// A rectangle on the ground: its middle, its sides in metres and how it is turned.
#[derive(Clone, Copy)]
struct Stake { middle: Spot, along: f64, across: f64, angle: f64 }

impl Stake {
    fn ring(&self) -> Ring { Ring::rectangle(self.middle, self.along, self.across, self.angle) }
    /// Middle, corners and the middles of the sides.
    fn looks(&self, ring: &Ring) -> [Spot; 9] {
        let r = &ring.0;
        let h = |i: usize| shapes::halfway(r[i], r[(i + 1) % 4]);
        [self.middle, r[0], r[1], r[2], r[3], h(0), h(1), h(2), h(3)]
    }
}

impl Waterside {
    fn has(&self, land: &Land, river: ReachId) -> bool { match self { Waterside::Any => ask::carries_boats(land, river), Waterside::Rivers(these) => these.contains(&river) } }
}

struct Search<'a> { land: &'a Land, want: &'a PlotWant, all: &'a Catalogue, near: Spot, m2: f64, soft_hours: f64 }

pub(crate) fn plots(land: &Land, near: Spot, want: &PlotWant, all: &Catalogue, chance: Chance) -> Vec<Plot> {
    let m2 = (want.floor_m2 + want.yard_m2).max(20.0);
    let within = want.within_m.max(maths::sqrt(m2));
    let soft_hours = work::loosest(all).and_then(|r| all.rocks.get(r)).map_or(1.0, |r| r.dig_hours_m3);
    let search = Search { land, want, all, near, m2, soft_hours };
    let around = Bounds::of(&[near]).grown(within);

    let mut stakes: Vec<Stake> = Vec::new();
    search.cleared(&around, within, &mut stakes);
    if let Some(bed) = want.over {
        search.over(bed, within, chance, &mut stakes);
    } else if let Some(side) = &want.on_water {
        search.by_water(side, &around, within, chance, &mut stakes);
    } else {
        search.along_streets(&around, within, chance, &mut stakes);
        search.about(within, chance, &mut stakes);
    }

    // Along forty streets three hundred places are judged for one plot, and none of them looks at another. As long as one did it after the other everybody waited for whoever staked his ground today.
    let mut judged: Vec<(f64, Stake)> = stakes.into_par_iter().with_min_len(8).filter_map(|s| search.judge(&s).map(|h| (h, s))).collect();
    let by_ease = |a: &(f64, Stake), b: &(f64, Stake)| a.0.total_cmp(&b.0).then(a.1.middle.cmp(&b.1.middle));
    judged.sort_by(by_ease);
    judged.truncate(MEASURED);
    judged.par_iter_mut().with_max_len(1).for_each(|j| search.walk_round(j));
    judged.sort_by(by_ease);

    let measure = |(_, stake): &(f64, Stake)| {
        let edge = stake.ring();
        let work = work::ground_work(land, &edge, want.weighs_t_m2, all);
        let hours = work::hours(&work, all, land) + search.sinking(stake.middle);
        (*stake, edge, work, hours)
    };
    let measured: Vec<_> = judged.par_iter().with_max_len(1).map(measure).collect();
    let mut found: Vec<(f64, Plot)> = Vec::new();
    for (stake, edge, work, hours) in measured {
        if found.iter().any(|(_, p)| shapes::common_m2(&p.edge, &edge) > 0.5) { continue; }
        let Some(tract) = ask::tract_at(land, stake.middle).filter(|_| hours.is_finite()) else { continue };
        let gate = (0..4)
            .map(|i| shapes::halfway(edge.0[i], edge.0[(i + 1) % 4]))
            .min_by(|a, b| a.far(near).total_cmp(&b.far(near)).then(a.cmp(b)))
            .unwrap_or(stake.middle);
        let plot = Plot {
            gate,
            tract,
            work,
            to_boats_m: ask::boats_within(land, gate, f64::INFINITY).map(|b| b.1),
            to_river_m: ask::river_from(land, gate).map(|r| r.1),
            edge,
        };
        found.push((hours, plot));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.gate.cmp(&b.1.gate)));
    found.truncate(TOLD);
    found.into_iter().map(|f| f.1).collect()
}

/// The corners of a yard and the middles of its sides.
fn round(edge: &Ring) -> impl Iterator<Item = Spot> + '_ { shapes::sides(edge).flat_map(|(a, b)| [a, shapes::halfway(a, b)]) }

/// The river to whose bank a yard comes down, of those that will do.
pub(crate) fn river_along(land: &Land, edge: &Ring, will_do: impl Fn(ReachId) -> bool) -> Option<ReachId> {
    let near = |at: Spot| land.near.reaches.nearest_within(at, BY_WATER_M, |r| will_do(r).then(|| ask::from_bank(land, r, at)));
    round(edge).filter_map(near).filter(|r| r.1 <= BY_WATER_M).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).map(|r| r.0)
}

impl Search<'_> {
    /// A stake at a spot, turned as somebody would turn it: along the street if one is
    /// near, else along the hill, and the narrower across the hill the steeper it is.
    /// On one slope a floor twice as wide takes eight times the earth.
    fn stake(&self, middle: Spot) -> Option<Stake> {
        let u = ask::under(self.land, middle)?;
        let slope = u.slope as f64;
        let long = 1.5 + 12.0 * slope;
        let across = maths::sqrt(self.m2 / long);
        let near = Bounds::of(&[middle]).grown(across + STREET_DEEP_M.value);
        let street = self
            .land
            .near
            .streets
            .meeting(&near)
            .into_iter()
            .filter(|s| self.land.streets[*s].gone.is_none())
            .filter_map(|s| {
                let line = &self.land.streets[s].line;
                let (_, along, far) = line.nearest(middle)?;
                Some((far, line.at(along)?.1))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let angle = match street {
            Some((far, angle)) if far < across + STREET_DEEP_M.value => angle,
            _ => u.falls_to as f64 + maths::PI / 2.0,
        };
        Some(Stake { middle, along: across * long, across, angle })
    }

    /// Where something stood and is gone.
    fn cleared(&self, around: &Bounds, within: f64, out: &mut Vec<Stake>) {
        for id in self.land.near.sites.meeting(around) {
            let s = &self.land.sites[id];
            if s.gone.is_none() || matches!(s.what, SiteUse::Way(_) | SiteUse::Pit | SiteUse::Reservoir) { continue; }
            // Somewhat too small will not do; much too large still will.
            if s.edge.0.len() < 3 || s.edge.area_m2() < self.m2 * 0.8 { continue; }
            let Some((a, b)) = shapes::sides(&s.edge).max_by(|x, y| x.0.far(x.1).total_cmp(&y.0.far(y.1))) else { continue };
            let long = a.far(b).max(1.0);
            // As long as the old side allows, and no thinner than one to four.
            let along = long.clamp(maths::sqrt(self.m2), maths::sqrt(self.m2 * 4.0));
            let middle = shapes::inner_spot(&s.edge);
            if middle.far(self.near) > within { continue; }
            if self.want.over.is_some_and(|bed| !self.land.beds.get(bed).is_some_and(|l| l.edge.holds(middle))) { continue; }
            if self.want.on_water.as_ref().is_some_and(|side| !self.on_the_bank(side, &s.edge)) { continue; }
            let angle = maths::atan2(b.y as f64 - a.y as f64, b.x as f64 - a.x as f64);
            out.push(Stake { middle, along, across: self.m2 / along, angle });
        }
    }

    /// Does a yard come down to the water? One that was staked along it does, whatever stood there.
    fn on_the_bank(&self, side: &Waterside, edge: &Ring) -> bool {
        let shore = |at: Spot| self.land.near.shore.nearest_within(at, BY_WATER_M, |s| Some(s.far(at))).is_some_and(|s| s.1 <= BY_WATER_M);
        river_along(self.land, edge, |r| side.has(self.land, r)).is_some() || *side == Waterside::Any && round(edge).any(shore)
    }

    /// Here and there: spots on a widening turn, each a little off by luck. They lie as
    /// close together far out as near by.
    fn about(&self, within: f64, chance: Chance, out: &mut Vec<Stake>) {
        // Turning by this share of the full round each time never comes back to a line.
        let golden = maths::TAU * 0.381_966_011_250_105;
        let begin = chance.why("which way first").between(0.0, maths::TAU);
        for i in 0..PLACES {
            let luck = chance.why("how far").nth(i as i64);
            let far = within * maths::sqrt((i as f64 + luck.unit()) / PLACES as f64);
            out.extend(self.stake(self.near.step(begin + golden * i as f64, far)));
        }
    }

    /// With its long side to a street, just behind the paving: that is where one looks for a
    /// school or a hall, and where a works has its gate.
    fn along_streets(&self, around: &Bounds, within: f64, chance: Chance, out: &mut Vec<Stake>) {
        const FROM_PAVING_M: f64 = 2.0;
        let along = maths::sqrt(self.m2 * 1.6);
        let across = self.m2 / along;
        let mut near: Vec<(f64, StreetId)> = self
            .land
            .near
            .streets
            .meeting(around)
            .into_iter()
            .filter(|s| self.land.streets[*s].gone.is_none())
            .filter_map(|s| Some((self.land.streets[s].line.nearest(self.near)?.2, s)))
            .filter(|s| s.0 <= within)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(PLACES);
        for (_, id) in near {
            let s = &self.land.streets[id];
            let long = s.line.length_m();
            let step = along.max(long / 4.0);
            let mut at = chance.why("along a street").who(s.key).unit() * step;
            while at < long {
                if let Some((on, angle)) = s.line.at(at) {
                    let off = s.half_m as f64 + FROM_PAVING_M + across / 2.0;
                    let sides: &[f64] = if s.plan.sides() == 1 { &[] } else { &[1.0, -1.0] };
                    for side in sides {
                        let middle = on.step(angle + side * maths::PI / 2.0, off);
                        if middle.far(self.near) <= within { out.push(Stake { middle, along, across, angle }); }
                    }
                }
                at += step;
            }
        }
    }

    fn over(&self, bed: BedId, within: f64, chance: Chance, out: &mut Vec<Stake>) {
        let Some(lode) = self.land.beds.get(bed) else { return };
        let (mut spots, _) = shapes::strew(&lode.edge, PLACES);
        spots.push(shapes::inner_spot(&lode.edge));
        // The bed may be far larger than the plot: shift each spot a little.
        let step = maths::sqrt(lode.edge.area_m2() / PLACES as f64) / 3.0;
        for (i, s) in spots.into_iter().enumerate() {
            let luck = chance.why("over the bed").nth(i as i64);
            let at = s.step(luck.nth(1).between(0.0, maths::TAU), luck.nth(2).between(0.0, step));
            let at = if lode.edge.holds(at) { at } else { s };
            if at.far(self.near) <= within { out.extend(self.stake(at)); }
        }
    }

    fn by_water(&self, side: &Waterside, around: &Bounds, within: f64, chance: Chance, out: &mut Vec<Stake>) {
        // Long side to the water.
        let along = maths::sqrt(self.m2 * 2.0);
        let across = self.m2 / along;
        for id in self.land.near.reaches.meeting(around).into_iter().filter(|r| side.has(self.land, *r)) {
            let r = &self.land.reaches[id];
            let step = (within / 10.0).max(along);
            let mut at = chance.why("along the river").who(r.key).unit() * step;
            let long = r.line.length_m();
            while at < long {
                if let Some((s, angle)) = r.line.at(at) {
                    if s.far(self.near) <= within {
                        let off = r.bed_m() as f64 / 2.0 + FROM_BANK_M + across / 2.0;
                        for side in [1.0, -1.0] {
                            out.push(Stake { middle: s.step(angle + side * maths::PI / 2.0, off), along, across, angle });
                        }
                    }
                }
                at += step;
            }
        }
        if *side != Waterside::Any { return; }
        let shore: Vec<Spot> = self.land.near.shore.meeting(around).into_iter().filter(|s| s.far(self.near) <= within).collect();
        // Not every corner of a long coast, but some of all of it.
        let every = (shore.len() / PLACES).max(1);
        let first = chance.why("along the shore").below(every as u64) as usize;
        for s in shore.into_iter().skip(first).step_by(every) {
            let dry = |angle: f64| ask::under(self.land, s.step(angle, 30.0)).is_some_and(|u| u.wet == Wet::Dry);
            // Inland is where both it and its neighbours to either side are dry.
            let eighth = maths::TAU / 8.0;
            let inland = (0..8).map(|k| k as f64 * eighth).find(|a| dry(*a) && dry(a - eighth) && dry(a + eighth) && !dry(a + maths::PI));
            if let Some(a) = inland {
                out.push(Stake { middle: s.step(a, across / 2.0 + 2.0 * FROM_BANK_M), along, across, angle: a + maths::PI / 2.0 });
            }
        }
    }

    /// Hours to sink a shaft to the bed from here, when one is wanted.
    fn sinking(&self, at: Spot) -> f64 {
        self.want.over.and_then(|b| ask::lode_top_m(self.land, b, at)).map_or(0.0, |m| m * SINK_HOURS_M.value)
    }

    /// A quick look: hours it would take, about. None where it cannot be.
    fn judge(&self, stake: &Stake) -> Option<f64> {
        let edge = stake.ring();
        let looks = stake.looks(&edge);
        // Whether it is free comes first: that is quickly asked, half of all places fall by it, and what the ground is like at nine spots takes twenty times as long.
        if let Some(bed) = self.want.over {
            if !self.land.beds.get(bed)?.edge.holds(stake.middle) { return None; }
        }
        // What one holds oneself stands there as well, and the land gives no plot over it.
        if ask::stands_on(self.land, &edge, Some(SiteUse::Works), |_| false).is_some() { return None; }
        let near = edge.bounds();
        let mut streets = self.land.near.streets.meeting(&near.grown(work::DEEPEST_M));
        streets.retain(|id| {
            let s = &self.land.streets[*id];
            s.gone.is_none() && s.line.bounds().grown((s.half_m + s.deep_m) as f64).meets(&near)
        });
        // Nobody shuts a street, and a yard keeps off its paving.
        let shuts = |s: &crate::Street| shapes::line_meets(&s.line, &edge) || looks.iter().any(|l| shapes::off_line_m(&s.line, *l) < s.half_m as f64);
        if streets.iter().any(|id| shuts(&self.land.streets[*id])) { return None; }
        // A river may pass between the nine spots that are looked at below.
        if ask::river_through(self.land, &edge) { return None; }
        let mut high = [0.0f64; 9];
        let (mut hours_m3, mut damp) = (0.0f64, 0.0f64);
        for (i, at) in looks.iter().enumerate() {
            let (u, water) = ask::under_and_damp(self.land, *at)?;
            if u.wet != Wet::Dry { return None; }
            if i == 0 && self.want.steepest > 0.0 && u.slope as f64 > self.want.steepest { return None; }
            high[i] = u.height_m as f64;
            let rock = self.all.rocks.get(u.rock).map_or(self.soft_hours, |r| r.dig_hours_m3);
            // Under a metre of cover one is soon in the rock.
            hours_m3 += if u.cover_m > 1.0 { self.soft_hours } else { rock } / 9.0;
            damp += water / 9.0;
        }
        let mean = high.iter().sum::<f64>() / 9.0;
        let off = high.iter().map(|h| (h - mean).abs()).sum::<f64>() / 9.0;
        // Half of what is off is cut and the other half filled.
        let mut hours = self.m2 * off / 2.0 * (hours_m3 + FILL_HOURS.value + work::carry_hours(&Givens::default(), 100.0));
        if damp > DRAIN_FROM.value { hours += self.m2 * DRAIN_HOURS.value; }
        for id in streets {
            // Houses on so much of its plots would have to go.
            let houses: u32 = self.land.streets[id].houses.iter().map(|h| h.count).sum();
            if houses > 0 { hours += houses as f64 * work::street_share(self.land, id, &edge) * HOUSE_HOURS.value; }
        }
        Some(hours + self.sinking(stake.middle))
    }

    /// Is it better a little to one side? Tried twice, the second time with half the step.
    fn walk_round(&self, j: &mut (f64, Stake)) {
        // Along the water one stays where one is: a step inland and the water is gone.
        if self.want.on_water.is_some() { return; }
        for far in [0.6, 0.3] {
            let from = *j;
            for k in 0..4 {
                let angle = from.1.angle + maths::PI / 2.0 * k as f64;
                let side = if k % 2 == 0 { from.1.along } else { from.1.across };
                let Some(next) = self.stake(from.1.middle.step(angle, side * far)) else { continue };
                if next.middle.far(self.near) > self.want.within_m.max(maths::sqrt(self.m2)) { continue; }
                if let Some(h) = self.judge(&next) {
                    if h < j.0 { *j = (h, next); }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GroundAct, Holding, Reach, ReachEnd, Terrain, Tract, Use};

    /// A yard lies on a river when it comes down to its bank, and not when the river can only be seen from it.
    #[test]
    fn a_yard_on_the_bank() {
        let mut land = Land::default();
        land.region.outline = Ring::rectangle(Spot::from_m(0.0, 0.0), 4000.0, 4000.0, 0.0);
        let line = Line(vec![Spot::from_m(-2000.0, 0.0), Spot::from_m(2000.0, 0.0)]);
        let river = land.reaches.add(Reach { key: Key(1), line, down: None, ends: ReachEnd::River, flow: [1.0; 12], wide_m: 20.0, deep_m: 1.0, fall_m: 2.0, tidal: false, salt: false });
        land.wake();
        let bank_m = land.reaches[river].bed_m() as f64 / 2.0;
        let yard = |from_bank: f64| Ring::rectangle(Spot::from_m(300.0, bank_m + from_bank + 25.0), 100.0, 50.0, 0.0);
        assert_eq!([FROM_BANK_M, 300.0].map(|m| land.river_along(&yard(m))), [Some(river), None]);
        assert_eq!(river_along(&land, &yard(FROM_BANK_M), |r| r != river), None);
    }

    /// A level land four kilometres wide with a river through its middle, from west to east.
    fn by_a_river() -> (Land, f64) { by_a_river_that_runs(&[(-2000.0, 0.0), (2000.0, 0.0)]) }

    fn by_a_river_that_runs(along: &[(f64, f64)]) -> (Land, f64) {
        let edge = Ring::rectangle(Spot::default(), 4000.0, 4000.0, 0.0);
        let mut land = Land::default();
        land.region.outline = edge.clone();
        land.terrain = std::sync::Arc::new(Terrain {
            points: edge.0.clone(), height_m: vec![20.0; 4], rock: vec![RockId(0); 4], cover_m: vec![5.0; 4], water: vec![Wet::Dry; 4], soil: vec![100; 4], damp: vec![0; 4],
            triangles: vec![[0, 1, 2], [0, 2, 3]], tract: vec![TractId(0); 2], ..Terrain::default()
        });
        land.tracts.add(Tract {
            key: Key(1), edge, area_m2: 16_000_000, middle: Spot::default(), beside: Vec::new(), rock: RockId(0), soil: 0.4, slope: 0.0, height_m: 20.0, wet: 0.0, warmth_c: [0.0; 12], rain_mm: [0.0; 12],
            river: None, by_sea: false, old_land: 0, held: vec![Holding { what: Use::Wild, m2: 16_000_000, holder: Party::Nobody, since: Day(0) }], homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
        });
        let line = Line(along.iter().map(|(x, y)| Spot::from_m(*x, *y)).collect());
        let river = land.reaches.add(Reach { key: Key(1), line, down: None, ends: ReachEnd::LeavesRegion, flow: [1.0; 12], wide_m: 20.0, deep_m: 1.0, fall_m: 2.0, tidal: false, salt: false });
        land.wake();
        let bank_m = land.reaches[river].bed_m() as f64 / 2.0;
        (land, bank_m)
    }

    /// A works as wide as a street is long got ground on both banks: the river ran between the nine spots that are looked at, and its halls stood in the water.
    #[test]
    fn no_yard_lies_across_a_river() {
        let (land, bank_m) = by_a_river();
        let (want, all) = (PlotWant::default(), Catalogue::default());
        let search = Search { land: &land, want: &want, all: &all, near: Spot::default(), m2: 40_000.0, soft_hours: 1.0 };
        let stake = |north: f64| Stake { middle: Spot::from_m(0.0, north), along: 200.0, across: 200.0, angle: 0.0 };
        assert!(search.judge(&stake(50.0)).is_none());
        assert!(search.judge(&stake(bank_m + 104.0)).is_some());
    }

    /// The fence round a pit beside a river comes down to the bank and no further, and goes round it where nothing is in its way.
    #[test]
    fn a_fence_stops_at_the_bank() {
        let (land, bank_m) = by_a_river();
        let fence = |at: Spot| Ring((0..7).map(|k| at.step(maths::TAU * k as f64 / 7.0, 120.0)).collect());
        let by_it = Spot::from_m(0.0, 50.0);
        let stops = land.up_to_the_water(by_it, &fence(by_it)).unwrap();
        assert!(stops.0.iter().all(|s| s.m().1 >= bank_m - 0.1) && stops.0.iter().any(|s| s.m().1 < bank_m + 1.5), "{stops:?}");
        assert!(stops.holds(by_it) && !ask::river_through(&land, &stops));
        let off_it = Spot::from_m(0.0, 400.0);
        assert_eq!(land.up_to_the_water(off_it, &fence(off_it)), Some(fence(off_it)));
        assert_eq!(land.up_to_the_water(Spot::default(), &fence(Spot::default())), None);
    }

    /// From a pit close to where a river begins one sees the far corners of its fence just past the bank or just not, however little it is turned. Where a side was led along the
    /// bank it was halved for ever there, and the game ended without a word.
    #[test]
    fn a_fence_round_the_end_of_a_river_has_an_end() {
        let (land, bank_m) = by_a_river_that_runs(&[(0.0, 0.0), (700.0, 30.0), (2000.0, 0.0)]);
        let spot = Spot::from_m(-5.0, -bank_m - 2.0);
        for turn in 0..5_000 {
            let fence = Ring((0..7).map(|k| spot.step(maths::TAU * (k as f64 + turn as f64 / 5_000.0) / 7.0, 300.0)).collect());
            let stops = land.up_to_the_water(spot, &fence).unwrap();
            assert!(stops.0.len() < 40, "{}", stops.0.len());
        }
    }

    /// A pit in whose side a river bends is widened every year for twenty years, and gets all the ground it wants on the side away from the water.
    #[test]
    fn a_pit_by_a_river_goes_on_growing() {
        let (land, bank_m) = by_a_river_that_runs(&[(-2000.0, -900.0), (0.0, 0.0), (2000.0, -900.0)]);
        let spot = Spot::from_m(0.0, 60.0);
        let mut pit = land.up_to_the_water(spot, &Ring((0..7).map(|k| spot.step(maths::TAU * k as f64 / 7.0, 120.0)).collect())).unwrap();
        for _ in 0..20 {
            let wants = pit.area_m2() * 1.25;
            pit = land.widened(&pit, wants).unwrap();
            assert!(pit.area_m2() > wants * 0.97 && !ask::river_through(&land, &pit));
            assert!(pit.0.iter().all(|s| shapes::off_line_m(&land.reaches[ReachId(0)].line, *s) >= bank_m - 0.1));
        }
    }

    /// A hillside with one level place on it, and on that stands the council's own church. Its next hall goes beside it, and the land gives the ground.
    #[test]
    fn nobody_is_sent_to_build_over_his_own_church() {
        let edge = Ring::rectangle(Spot::default(), 4000.0, 4000.0, 0.0);
        let mut land = Land::default();
        land.region.outline = edge.clone();
        land.terrain = std::sync::Arc::new(Terrain {
            points: edge.0.clone(),
            height_m: edge.0.iter().map(|s| 200.0 + s.m().0 as f32 * 0.05).collect(),
            rock: vec![RockId(0); 4],
            cover_m: vec![5.0; 4],
            water: vec![Wet::Dry; 4],
            soil: vec![100; 4],
            damp: vec![0; 4],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            tract: vec![TractId(0); 2],
            ..Terrain::default()
        });
        land.tracts.add(Tract {
            key: Key(1), edge, area_m2: 16_000_000, middle: Spot::default(), beside: Vec::new(), rock: RockId(0), soil: 0.4, slope: 0.05, height_m: 200.0, wet: 0.0, warmth_c: [0.0; 12], rain_mm: [0.0; 12],
            river: None, by_sea: false, old_land: 0, held: vec![Holding { what: Use::Wild, m2: 16_000_000, holder: Party::Nobody, since: Day(0) }], homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
        });
        land.wake();
        let council = Party::Council(TownId(0));
        let of = |edge: Ring| GroundAct::Take { holder: council, what: SiteUse::Public(BuildId(0)), gate: edge.0[0], edge, level_m: 200.0, town: Some(TownId(0)) };
        let yard = Ring::rectangle(Spot::default(), 60.0, 40.0, 0.0);
        assert!(land.act(of(yard.clone()), Day(1)).is_ok());
        let want = PlotWant { floor_m2: 200.0, yard_m2: 200.0, within_m: 180.0, ..PlotWant::default() };
        let plots = land.plots(Spot::default(), &want, &Catalogue::default(), Chance::new(1));
        assert!(!plots.is_empty() && plots.iter().all(|p| shapes::common_m2(&p.edge, &yard) < 1.0));
        assert!(land.act(of(plots[0].edge.clone()), Day(2)).is_ok());
    }
}
