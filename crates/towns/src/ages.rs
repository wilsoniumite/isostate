//! A town laid out age by age, as its people came.
//!
//! The old towns of the first day have a past, and it shows: houses of many years stand along
//! streets of many years. So their past is gone through once more, a generation at a time. In
//! each of them people come, some old houses make way for better ones, free plots are built on
//! from the market place outward, and when a street is full another leaves it. Every one of
//! these steps is the one that `streets` takes in the game, by the same worth of the ground, the
//! same homes and the same lines; only the prices are missing, so that everything is reckoned in
//! hours of work.
//!
//! A town that is looked at by command (`iso-run view --town`) goes through the same, up to
//! whatever year is asked for, with what was known in each.

use crate::feeds;
use crate::given::*;
use crate::homes::{self, Home, Sky};
use crate::layout::{self, Drawer, Laid, Room, Wanted};
use crate::premises::{self, Premises};
use crate::streets::plan_for;
use crate::worth::Curve;
use base::*;
use board::{FirstStreet, OldYard};
use facts::Catalogue;
use land::{Houses, Land, StreetPlan};

/// How a place came to be what it is: figures by the year.
pub(crate) struct Past<'a> {
    pub from: i32,
    pub to: i32,
    pub people: &'a (dyn Fn(i32) -> f64 + Sync),
    pub rooms_a_head: &'a (dyn Fn(i32) -> f64 + Sync),
    /// What a kilometre costs beside walking it.
    pub pace: &'a (dyn Fn(i32) -> f64 + Sync),
    /// Houses that one builder puts up at a time.
    pub at_once: &'a (dyn Fn(i32) -> f64 + Sync),
    /// Years until what somebody has found out is how houses are built everywhere.
    pub behind: &'a (dyn Fn(i32) -> f64 + Sync),
}

/// Something with a yard of its own that was built in the town in some year.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Yard { pub year: i32, pub what: BuildId, pub m2: f64, pub where_: Where }

/// Where people would have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Where {
    /// On the market place, or as near to it as there was room in that year.
    Middle,
    /// Among the houses of a quarter that has none yet.
    Quarter,
    /// Where the last houses stood in that year, and ground was cheap.
    Edge,
    /// The same, by the water.
    Water,
}

/// The market place and the roads that meet there: which way each of them goes, and the road
/// itself if it is there already.
pub(crate) struct Heart { pub at: Spot, pub roads: Vec<(f64, Option<Line>)>, pub market: bool, pub quay: bool, pub barriers: Vec<Laid>, pub kept: Vec<Ring> }

impl Heart {
    pub fn new(at: Spot, roads: Vec<f64>, market: bool, quay: bool) -> Heart { Heart { at, roads: roads.into_iter().map(|h| (h, None)).collect(), market, quay, barriers: Vec::new(), kept: Vec::new() } }
}

pub(crate) struct Ages<'a> {
    pub all: &'a Catalogue,
    pub g: &'a Givens,
    pub land: &'a Land,
    pub day: Day,
    pub known: &'a Known,
    pub luck: Chance,
    /// Lanes that wind, or streets laid out by a surveyor on the day the town was founded.
    pub surveyed: bool,
}

/// What goods cost in hours in each age, worked out once for all towns.
#[derive(Clone, Debug)]
pub(crate) struct Known {
    by_year: Vec<(i32, Vec<f64>)>,
    /// When each idea was had: for a town that is looked at in its own year, and in a country with a
    /// past of its own when it came there.
    came: Table<IdeaId, Option<i32>>,
}

impl Known {
    pub fn of(all: &Catalogue, years: impl Iterator<Item = i32>) -> Known { Known::since(all, Table::from_vec(all.ideas.rows().iter().map(|i| Some(i.year)).collect()), years) }
    /// In a country that had its ideas in years of its own.
    pub fn here(all: &Catalogue, opening: &board::Opening, years: impl Iterator<Item = i32>) -> Known { if opening.past.ideas.is_empty() { Known::of(all, years) } else { Known::since(all, opening.past.ideas.clone(), years) } }

    fn since(all: &Catalogue, came: Table<IdeaId, Option<i32>>, years: impl Iterator<Item = i32>) -> Known {
        use rayon::prelude::*;
        // Nobody wrote down what was known before the first year. It is taken to be the same.
        let mut years: Vec<i32> = years.map(|y| y.max(calendar::FIRST_YEAR)).collect();
        years.sort_unstable();
        years.dedup();
        let by_year = years.into_par_iter().map(|y| (y, feeds::hours_in(all, &|i| came[i].is_some_and(|c| c <= y)))).collect();
        Known { by_year, came }
    }
    /// Every home that is known in a year, by itself among its fields.
    pub fn homes(&self, all: &Catalogue, year: i32, t: &land::Tract, sky: &Sky, g: &Givens) -> Vec<Home> { self.at(year).map_or_else(Vec::new, |(y, hours)| homes::of_old(all, hours, &self.knew(*y), t, sky, false, g)) }
    fn knew(&self, year: i32) -> impl Fn(IdeaId) -> bool + '_ { move |i| self.came.get(i).copied().flatten().is_some_and(|c| c <= year) }
    fn at(&self, year: i32) -> Option<&(i32, Vec<f64>)> { self.by_year.iter().rev().find(|k| k.0 <= year.max(calendar::FIRST_YEAR)).or(self.by_year.first()) }
}

/// The years at which one looks at a town again: a generation at a time while little changes.
pub(crate) fn steps(from: i32, to: i32) -> Vec<i32> {
    let mut out = Vec::new();
    let mut y = from;
    while y < to {
        y += match y { ..1600 => 100, 1600..1750 => 50, 1750..1800 => 25, 1800..1950 => 10, _ => 15 };
        out.push(y.min(to));
    }
    out
}

/// `spent_m` is the least depth of plots for which no street could leave it any more: there is less
/// room from one age to the next, and nobody asks the same twice.
/// `way_m` is how far it is from its middle to the market, in metres walked.
struct Row { plan: StreetPlan, front_m: f64, used_m: f64, saves: f64, houses: Vec<Houses>, spent_m: f64, laid: i32, slope: f64, way_m: f64 }

impl Row {
    /// Metres of front, of the street and of the courts behind it where ground is dear.
    fn holds(&self, far: f64, deep_m: f64) -> f64 {
        const COURTS_FROM_M: f64 = 40.0;
        let dear = if far > 0.0 { maths::ease(0.45, 0.9, self.saves / far) } else { 0.0 };
        self.front_m * if deep_m >= COURTS_FROM_M { 1.0 + 0.8 * dear } else { 1.0 }
    }
}

/// What became of a place.
/// Its yards stand with their place on the list that was asked for.
pub(crate) struct Grown { pub streets: Vec<FirstStreet>, pub kept: Vec<(usize, OldYard)>, pub premises: Vec<Premises>, pub bridges: Vec<Line>, pub reach_m: f64 }

struct Town<'a> {
    a: &'a Ages<'a>,
    heart: &'a Heart,
    laid: Vec<Laid>,
    near: Drawer,
    rows: Vec<Row>,
    shut: Vec<Ring>,
    kept: Vec<(usize, OldYard)>,
    /// Shops and offices with a house of their own, and the outline of each among `shut`.
    premises: Vec<Premises>,
    /// Where the town itself has gone over a river or a railway, and the bridges for it.
    crossed: Vec<Spot>,
    bridges: Vec<Line>,
    /// The roads out of it, how far along each of them houses stand, and whether carts go there
    /// already, over every river on the way.
    roads: Vec<(Line, f64, bool)>,
    tract: TractId,
    sky: Sky,
    /// What a metre along one of the roads out costs beside one through the lanes.
    ride: f64,
}

impl Ages<'_> {
    pub fn grow(&self, heart: &Heart, past: &Past, yards: &[Yard]) -> Grown { self.grow_with(heart, past, yards, None) }

    /// The same with shops and offices that have a house of their own.
    pub fn grow_with(&self, heart: &Heart, past: &Past, yards: &[Yard], wanted: Option<&premises::Wanted>) -> Grown {
        let empty = Grown { streets: Vec::new(), kept: Vec::new(), premises: Vec::new(), bridges: Vec::new(), reach_m: 0.0 };
        let Some(tract) = self.land.tract_at(heart.at) else { return empty };
        let mut t = Town { a: self, heart, laid: Vec::new(), near: Drawer::default(), rows: Vec::new(), shut: heart.kept.clone(), kept: Vec::new(), premises: Vec::new(), crossed: Vec::new(), bridges: Vec::new(), roads: Vec::new(), tract, ride: 1.0, sky: Sky::of(&self.land.tracts[tract]) };
        let mut yards: Vec<(usize, Yard)> = yards.iter().copied().enumerate().collect();
        yards.sort_by_key(|y| (y.1.year, y.0));
        let mut yards = yards.into_iter().peekable();
        let mut before = past.from;
        t.begin(past);
        for year in steps(past.from, past.to) {
            t.age(past, before, year, wanted);
            while let Some((n, y)) = yards.next_if(|y| y.1.year <= year) { t.stake(n, &y); }
            before = year;
        }
        // A street on which nobody ever built is no street.
        let reach_m = t.reach_m(0.95);
        let self_at = heart.at;
        let streets = t
            .laid
            .into_iter()
            .zip(t.rows)
            .filter(|(l, r)| !r.houses.is_empty() || r.plan == StreetPlan::Market || (r.plan == StreetPlan::OldRoad && l.around.lo.far(self_at) < reach_m))
            .map(|(l, r)| FirstStreet { line: l.line, plan: r.plan, half_m: l.half_m as f32, deep_m: l.deep_m as f32, saves: ByYear::of(r.saves as f32), laid: r.laid, houses: r.houses })
            .collect();
        // Nobody keeps up a bridge to where no house was built after all.
        const BESIDE_IT_M: f64 = 40.0;
        let streets: Vec<FirstStreet> = streets;
        let leads = |b: &Line| b.0.last().is_some_and(|to| streets.iter().any(|s| s.line.nearest_within(*to, BESIDE_IT_M).is_some()));
        let bridges = t.bridges.iter().filter(|b| leads(b)).cloned().collect();
        Grown { bridges, streets, kept: t.kept, premises: t.premises, reach_m }
    }

    fn homes(&self, year: i32, tract: TractId, sky: &Sky, close: bool) -> Vec<Home> {
        self.known.at(year).map_or_else(Vec::new, |(y, hours)| homes::of_old(self.all, hours, &self.known.knew(*y), &self.land.tracts[tract], sky, close, self.g))
    }
}

/// The middle of a street.
fn heart_of(l: &Laid) -> Spot { l.line.at(l.line.length_m() / 2.0).map_or(l.around.lo, |m| m.0) }

/// Which way two directions lie apart, 0 to PI.
fn apart(a: f64, b: f64) -> f64 { let d = (a - b).rem_euclid(maths::TAU); d.min(maths::TAU - d) }

impl Town<'_> {
    fn room(&self) -> Room<'_> { Room { land: self.a.land, day: self.a.day, laid: &self.laid, kept: &self.shut, barriers: &self.heart.barriers, near: Some(&self.near) } }
    fn rooms(&self) -> f64 { self.rows.iter().flat_map(|r| &r.houses).map(|h| homes::rooms_in(self.a.all, h.build, h.storeys) * h.count as f64).sum() }
    fn slope(&self, at: Spot) -> f64 { self.a.land.under(at).map_or(0.0, |u| u.slope as f64) }

    /// How far it would reach if its plots, streets and yards lay in a round about its middle, two
    /// parts of every three taken.
    fn round_m(&self) -> f64 {
        let streets: f64 = self.laid.iter().zip(&self.rows).filter(|(_, r)| !r.houses.is_empty()).map(|(l, _)| l.line.length_m() * 2.0 * l.reach()).sum();
        let yards: f64 = self.shut.iter().map(|y| y.area_m2()).sum();
        maths::sqrt(1.5 * (streets + yards) / maths::PI)
    }

    /// How far it is to the market, in metres walked. A town that rides goes along its main roads
    /// faster than through its lanes: horse buses, trams and later the buses run there. So ground
    /// near such a road is nearer than it looks on a map, and the town reaches out along it.
    fn way_m(&self, at: Spot) -> f64 {
        let middle = self.heart.at;
        let straight = at.far(middle);
        if self.ride >= 0.999 { return straight; }
        let by_road = |l: &Line| l.nearest_within(at, straight).map(|(_, along, off)| off + self.ride * (l.0[0].far(middle) + along));
        self.roads.iter().filter_map(|r| by_road(&r.0)).fold(straight, f64::min)
    }

    /// So far from the middle that this share of its rooms lies nearer.
    fn reach_m(&self, share: f64) -> f64 {
        let mut all: Vec<(f64, f64)> = self
            .laid
            .iter()
            .zip(&self.rows)
            .map(|(l, r)| (l.line.at(l.line.length_m() / 2.0).map_or(0.0, |m| m.0.far(self.heart.at)), r.houses.iter().map(|h| homes::rooms_in(self.a.all, h.build, h.storeys) * h.count as f64).sum()))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let whole: f64 = all.iter().map(|a| a.1).sum();
        let mut sum = 0.0;
        for (far, rooms) in &all {
            sum += rooms;
            if sum >= share * whole { return *far; }
        }
        0.0
    }

    fn enter(&mut self, line: Line, plan: StreetPlan, half_m: f64, deep_m: f64, front_m: f64, year: i32) {
        let slope = line.at(line.length_m() / 2.0).map_or(0.0, |m| self.slope(m.0));
        let laid = Laid::new(line, half_m, deep_m);
        let way_m = self.way_m(heart_of(&laid));
        self.near.put(&laid, self.laid.len());
        self.laid.push(laid);
        self.rows.push(Row { plan, front_m, used_m: 0.0, saves: 0.0, houses: Vec::new(), spent_m: f64::INFINITY, laid: year, slope, way_m });
    }

    // ------------------------------------------------------------ the first streets

    fn begin(&mut self, past: &Past) {
        let (land, at, luck) = (self.a.land, self.heart.at, self.a.luck);
        let most = (past.people)(past.to).max((past.people)(past.from)).max(50.0);
        let g = self.a.g;
        // Far enough for all the houses there will ever be, though they straggle.
        let far_m = 500.0 + 3.0 * maths::sqrt(most / 60.0 / maths::PI * 10_000.0);
        let headings: Vec<f64> = self.heart.roads.iter().map(|r| r.0).collect();
        let mut ends: Vec<Spot> = vec![at; headings.len()];
        if self.heart.market {
            // The market place lies along the road that goes most nearly straight through.
            let through = headings.iter().flat_map(|a| headings.iter().map(move |b| (*a, *b))).max_by(|x, y| apart(x.0, x.1).total_cmp(&apart(y.0, y.1))).map_or(0.0, |x| x.0);
            let long = (60.0 + 0.85 * maths::sqrt(most)).min(150.0);
            let half = (10.0 + 0.075 * maths::sqrt(most)).min(StreetPlan::Market.half_m() as f64);
            let mut best: Option<(f64, Line)> = None;
            // Turned and shifted until it lies on dry and level ground.
            for k in 0..60 {
                let turn = [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9, 1.2, -1.2, 1.57][k % 10];
                let shift = [0.0, 25.0, 50.0, 80.0, 120.0, 160.0][k / 10];
                let angle = through + turn;
                for side in [1.0, -1.0] {
                    let middle = at.step(angle + side * maths::PI / 2.0, shift);
                    let ring = Ring::rectangle(middle, long + 30.0, 2.0 * half + 44.0, angle);
                    if !self.room().is_open(&ring) { continue; }
                    let worth = turn.abs() * 0.3 + shift / 60.0;
                    if best.as_ref().is_none_or(|b| worth < b.0) { best = Some((worth, Line(vec![middle.step(angle, -long / 2.0), middle, middle.step(angle, long / 2.0)]))); }
                }
            }
            // On a slope that has no room for one the market is held in the road.
            if let Some((_, line)) = best {
                let (a, b) = (line.0[0], line.0[2]);
                let angle = layout::angle_to(a, b);
                ends = headings
                    .iter()
                    .map(|h| {
                        let on = apart(*h, angle);
                        if on < 1.0 { b } else if on > maths::PI - 1.0 { a } else { line.0[1] }
                    })
                    .collect();
                let front = 2.0 * line.length_m();
                self.enter(line, StreetPlan::Market, half, g.get(&BURGAGE_M), front, past.from);
            }
        }
        for (i, (from, (h, there))) in ends.into_iter().zip(&self.heart.roads).enumerate() {
            let road = match there {
                // The road that is there comes up to the market place, and into it at its end.
                Some(l) => {
                    let clear = from.far(at) + 45.0;
                    let first = l.0.iter().scan((0.0, l.0[0]), |s, p| { s.0 += s.1.far(*p); s.1 = *p; Some((s.0, *p)) }).find(|(_, p)| p.far(at) > clear).map_or(0.0, |x| x.0);
                    let rest = layout::part(l, first, l.length_m().min(first + far_m));
                    Some(Line(std::iter::once(from).chain(rest.0).collect()))
                }
                None => layout::road(land, from, *h, far_m, STREET_LEAST_M.value, luck.why("an old road").nth(i as i64)),
            };
            if let Some(l) = road { self.roads.push((l, 0.0, there.is_some())); }
        }
        if self.heart.quay {
            let half = StreetPlan::Quay.half_m() as f64;
            let long = (200.0 + 3.2 * maths::sqrt(most)).min(1000.0);
            let wanted = Wanted { plan: StreetPlan::Quay, long_m: long, half_m: half, deep_m: 30.0, front_m: 0.0 };
            if let Some(line) = layout::quay(land, at, long, half) {
                // Both ways along the water from where the market comes nearest to it, and each from
                // the first spot where there is room beside what is there.
                let (whole, near) = (line.length_m(), line.nearest(at).map_or(0.0, |n| n.1));
                let back = Line(layout::part(&line, 0.0, near).0.into_iter().rev().collect());
                for way in [layout::part(&line, near, whole), back] {
                    let long = way.length_m();
                    let lies = (0..12).map(|k| k as f64 * 15.0).take_while(|m| long - m > STREET_LEAST_M.value).find_map(|m| self.room().may_lie(None, layout::part(&way, m, long), &wanted));
                    if let Some(f) = lies { self.enter(f.line, StreetPlan::Quay, half, 30.0, f.front_m, past.from); }
                }
            }
        }
        for i in 0..self.roads.len() { self.along_the_road(i, 1.0, past.from); }
    }

    /// The next stretch of a road becomes a street. False when it can go no further.
    fn along_the_road(&mut self, i: usize, times: f64, year: i32) -> bool {
        let g = self.a.g;
        let village = !self.heart.market;
        let (plan, deep) = if village { (StreetPlan::Lane, 32.0) } else { (StreetPlan::OldRoad, if self.roads[i].1 < 260.0 { g.get(&BURGAGE_M) } else { 32.0 }) };
        let (line, from) = (&self.roads[i].0, self.roads[i].1);
        let whole = line.length_m();
        let long = (150.0 * times).min(g.get(&STREET_MOST_M));
        if whole - from < STREET_LEAST_M.value { return false; }
        let piece = layout::part(line, from, (from + long).min(whole));
        let wanted = Wanted { plan, long_m: long, half_m: plan.half_m() as f64, deep_m: deep, front_m: 0.0 };
        let bridged = self.roads[i].2;
        // Where a road that is there comes to a river it has a bridge or a ford, and houses stand on
        // the other side as well.
        let beyond = |from: f64| if bridged { from + 45.0 } else { whole };
        let Some(f) = self.room().may_lie(None, piece, &wanted) else {
            self.roads[i].1 = beyond(from);
            return false;
        };
        let end = f.line.length_m();
        // A few metres less than was asked for is only where the last look at the ground fell.
        const LAST_LOOK_M: f64 = 14.0;
        self.roads[i].1 = if end + LAST_LOOK_M < long.min(whole - from) { beyond(from + end) } else { from + end };
        self.enter(f.line, plan, wanted.half_m, deep, f.front_m, year);
        true
    }

    /// A town that has come to the bank of a river, or to a railway, goes on beyond it: a street that
    /// ends near by is led across, and becomes a road on the other side with houses along it. False
    /// if there is no place for it, or no need of another.
    fn go_across(&mut self, reach_m: f64, people: f64, year: i32, luck: Chance) -> bool {
        /// No street is led further than this to the bank.
        const FROM_M: f64 = 240.0;
        let g = self.a.g;
        let (apart_m, widest_m) = (g.get(&BRIDGES_APART_M), g.get(&BRIDGE_MOST_M));
        if people < g.get(&BRIDGE_PEOPLE) { return false; }
        let (land, middle) = (self.a.land, self.heart.at);
        let wet = |s: Spot| land.under(s).is_none_or(|u| u.wet != land::Wet::Dry || u.slope > 0.16);
        // A street, where on it, which way across, the near edge of what is crossed and the far one.
        let mut best: Option<(f64, usize, Spot, f64, Spot, Spot, bool)> = None;
        for (i, l) in self.laid.iter().enumerate() {
            let long = l.line.length_m();
            for m in [0.0, long * 0.5, long] {
                let Some((s, _)) = l.line.at(m) else { continue };
                if s.far(middle) > reach_m { continue; }
                let river = land.river_from(s).filter(|r| r.1 < FROM_M).map(|r| (&land.reaches[r.0].line, land.reaches[r.0].bed_m() as f64 / 2.0, true)).filter(|r| r.1 * 2.0 <= widest_m);
                let rails = self.heart.barriers.iter().map(|b| (&b.line, b.half_m, false));
                for (line, half, by_bridge) in river.into_iter().chain(rails) {
                    let Some((on, _, far)) = line.nearest_within(s, FROM_M + half) else { continue };
                    if far < half + 4.0 || self.crossed.iter().any(|c| c.far(on) < apart_m) { continue; }
                    let way = layout::angle_to(s, on);
                    let (near, beyond) = (on.step(way, -half - 5.0), on.step(way, half + if by_bridge { 14.0 } else { 6.0 }));
                    if [0.0, 40.0, 90.0, 140.0].iter().any(|m| wet(beyond.step(way, *m))) { continue; }
                    let worth = beyond.far(middle) + far * 1.5 + luck.why("where to go across").nth(i as i64).between(0.0, 60.0);
                    if best.as_ref().is_none_or(|b| worth < b.0) && self.room().may_lie(Some(i), Line(vec![s, near]), &Wanted { plan: StreetPlan::OldRoad, long_m: s.far(near), half_m: StreetPlan::OldRoad.half_m() as f64, deep_m: 30.0, front_m: 0.0 }).is_none_or(|f| f.line.length_m() > s.far(near) - 16.0) {
                        best = Some((worth, i, s, way, near, beyond, by_bridge));
                    }
                }
            }
        }
        let Some((_, i, s, way, near, beyond, by_bridge)) = best else { return false };
        let far_m = 300.0 + reach_m;
        let Some(road) = layout::road(land, beyond, way, far_m, STREET_LEAST_M.value, luck.why("the road beyond")) else { self.crossed.push(near); return true };
        let plan = StreetPlan::OldRoad;
        let wanted = Wanted { plan, long_m: s.far(near), half_m: plan.half_m() as f64, deep_m: 30.0, front_m: 0.0 };
        if s.far(near) > STREET_LEAST_M.value * 0.8 {
            if let Some(f) = self.room().may_lie(Some(i), Line(vec![s, near]), &wanted) { self.enter(f.line, plan, wanted.half_m, 30.0, f.front_m, year); }
        }
        self.crossed.push(near);
        if by_bridge { self.bridges.push(Line(vec![if s.far(near) < 45.0 { s } else { near.step(way, -12.0) }, beyond.step(way, 12.0)])); }
        // Its first houses stand there at once, however far the arms of the town reach by now.
        self.roads.push((road, 0.0, false));
        let n = self.roads.len() - 1;
        self.along_the_road(n, 1.0, year);
        true
    }

    // ------------------------------------------------------------ one age

    fn age(&mut self, past: &Past, before: i32, year: i32, wanted: Option<&premises::Wanted>) {
        let g = self.a.g;
        let village = !self.heart.market;
        let homes = self.a.homes(year - (past.behind)(year) as i32, self.tract, &self.sky, !village);
        if homes.is_empty() { return; }
        let rate = g.get(&cost::WAITING);
        let a_head = (past.rooms_a_head)(year);
        let rooms_wanted = (past.people)(year) * a_head * (1.0 + g.get(&EMPTY_USUAL));
        // An hour is worth an hour here: nothing has a price.
        let a_km = if self.heart.market { g.get(&TOWN_TRIPS) * 2.0 * g.get(&cost::HOUR_WALKING) / g.get(&cost::WALKS_KMH) / a_head * (past.pace)(year) } else { 0.0 };
        let round_km = (maths::sqrt(rooms_wanted / g.get(&ROOMS_A_HA) / 100.0 / maths::PI)).max(self.reach_m(0.9) / 1000.0);
        let far = a_km * round_km * g.get(&WINDS);
        let curve = Curve::of(&homes, rate, far, g.get(&FIELD_HOURS), g);
        let middle = self.heart.at;
        let custom = if village { 0.0 } else { g.get(&CUSTOM_HOURS) * maths::sqrt((past.people)(year)) };
        /// On the main roads of a town that rides, a metre costs so much of what one through its lanes
        /// does, at the least.
        const RIDE_LEAST: f64 = 0.68;
        self.ride = if village { 1.0 } else { maths::pow((past.pace)(year), 0.6).max(RIDE_LEAST) };
        let ways: Vec<f64> = self.laid.iter().map(|l| self.way_m(heart_of(l))).collect();
        let saves = |way_m: f64| (far - a_km * way_m / 1000.0 * g.get(&WINDS)).max(0.0);
        for (r, way_m) in self.rows.iter_mut().zip(ways) {
            r.way_m = way_m;
            r.saves = saves(way_m);
            // Whoever goes by there buys: shops pay for the ground in the middle, along the roads
            // most of all.
            let along = if matches!(r.plan, StreetPlan::Market | StreetPlan::OldRoad | StreetPlan::Quay) { 1.0 } else { 0.55 };
            r.saves += along * custom * maths::ease(0.62, 0.97, r.saves / far.max(1e-9));
        }
        let luck = self.a.luck.why("an age").nth(year as i64);
        self.pull_down(&homes, &curve, rate, before, year, luck);
        if let Some(w) = wanted { self.set_up(w, &homes, &curve, rate, before, year, luck); }

        let at_once = (past.at_once)(year).max(1.0);
        let mut left = rooms_wanted - self.rooms();
        // Free plots from the middle outward.
        let mut order: Vec<usize> = (0..self.rows.len()).collect();
        order.sort_by(|a, b| self.rows[*b].saves.total_cmp(&self.rows[*a].saves).then(a.cmp(b)));
        for i in order {
            if left <= 0.0 { break; }
            left -= self.build(i, &homes, &curve, far, rate, at_once, before, year, left, luck);
        }
        if !village { for _ in 0..3 { if !self.go_across(1000.0 * round_km + 250.0, (past.people)(year), year, luck) { break; } } }
        // Then new streets, until everybody has a room.
        let mut tries = 0i64;
        // Streets that send out no other in this age: what would be built there is too deep.
        let mut shut = vec![false; self.rows.len()];
        let mut round_now = self.round_m();
        while left > 1.0 && tries < 60_000 {
            tries += 1;
            if tries % 10 == 0 || tries < 60 { round_now = self.round_m(); }
            let luck = luck.why("a new street").nth(tries);
            // The old roads first: whoever goes by there brings custom.
            // And they are staked out well ahead, or the first lane that is laid would bar them.
            // But no arm of houses reaches out much further than the town would if all its ground lay
            // round its middle, or it would be nothing but arms.
            let reach = if village { 1600.0 * round_km } else { (1100.0 * round_km + 260.0).min(round_now + 10.0) };
            let next = (0..self.roads.len()).filter(|i| self.roads[*i].0.length_m() - self.roads[*i].1 > STREET_LEAST_M.value).map(|i| (self.roads[i].0.at(self.roads[i].1).map_or(f64::MAX, |s| self.way_m(s.0)), i)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, i)) = next.filter(|n| n.0 < reach) {
                if self.along_the_road(i, if village { 0.7 } else { 1.0 }, year) {
                    shut.push(false);
                    let n = self.rows.len() - 1;
                    self.rows[n].saves = self.laid[n].line.at(40.0).map_or(0.0, |m| saves(self.way_m(m.0)));
                    left -= self.build(n, &homes, &curve, far, rate, at_once, before, year, left, luck);
                }
                continue;
            }
            // Off the street nearest to the middle that has room beside it.
            /// No plot is shallower than this.
            const LEAST_DEEP_M: f64 = 25.0;
            let Some(parent) = (0..self.rows.len()).filter(|i| self.rows[*i].spent_m > LEAST_DEEP_M + 0.1 && !shut[*i]).min_by(|a, b| self.rows[*a].way_m.total_cmp(&self.rows[*b].way_m).then(a.cmp(b))) else { break };
            let of_parent = self.a.luck.why("an estate").nth(parent as i64 * 1000 + year as i64);
            let edge = self.laid[parent].line.at(self.laid[parent].line.length_m() / 2.0).map_or(middle, |m| m.0);
            let Some(home) = likely(self.a.all, &homes, &curve, self.rows[parent].saves, self.slope(edge), rate, of_parent, self.a.luck.why("the way of the town"), g) else { break };
            let count = (left / home.rooms as f64).clamp(2.0, (at_once * 1.5).max(2.0)) as u32;
            let wheels = (past.pace)(year) < 1.0 / g.get(&WHEELED);
            let plan = if village { StreetPlan::Lane } else { plan_for(g, wheels, &home, count, self.slope(edge), self.a.surveyed, of_parent) };
            let long = luck.why("how long");
            let long_m = match plan {
                StreetPlan::Lane => long.between(75.0, 190.0),
                StreetPlan::Row => of_parent.why("how long its rows are").between(110.0, 200.0),
                StreetPlan::Grid => of_parent.why("how long its blocks are").between(120.0, 180.0),
                StreetPlan::Close => long.between(60.0, 110.0),
                _ => long.between(140.0, g.get(&STREET_MOST_M)),
            };
            let deep = home.deep_m().min(75.0);
            if deep >= self.rows[parent].spent_m { shut[parent] = true; continue; }
            let w = Wanted { plan, long_m, half_m: plan.half_m() as f64, deep_m: deep, front_m: home.front_m() };
            let near = |at: Spot| -self.way_m(at);
            match self.room().branch(parent, &w, &near, 1500.0, luck) {
                Some((_, f)) => {
                    self.enter(f.line, plan, w.half_m, deep, f.front_m, year);
                    shut.push(false);
                    let n = self.rows.len() - 1;
                    self.rows[n].saves = saves(self.rows[n].way_m);
                    let own = if plan == StreetPlan::Lane { luck } else { of_parent };
                    left -= self.build_of(n, Some(home).filter(|_| plan != StreetPlan::Lane), &homes, &curve, far, rate, at_once, before, year, left, own);
                }
                None => self.rows[parent].spent_m = deep,
            }
        }
    }

    /// Old houses make way: those whose walls are through, one here and one there, and where ground
    /// has become worth more than what stands on it a whole piece of the street at once, for one
    /// owner buys his neighbours out and builds something larger.
    fn pull_down(&mut self, homes: &[Home], curve: &Curve, rate: f64, before: i32, year: i32, luck: Chance) {
        /// Share of the front of a street that is built anew in a year, where that is worth just as
        /// much as what stands there.
        const ANEW: f64 = 0.012;
        let g = self.a.g;
        let let_out = 1.0 - g.get(&EMPTY_USUAL);
        let all = self.a.all;
        let years = (year - before).max(1) as f64;
        let latest = self.a.day.year();
        let habit = self.a.luck.why("the way of the town");
        for (i, r) in self.rows.iter_mut().enumerate() {
            let luck = luck.why("what goes").nth(i as i64);
            let room = (curve.edge_room as f64 + r.saves) * let_out;
            let front = |h: &Houses| all.builds.get(h.build).map_or(5.0, |b| land::plot_of(b).front_m);
            // What a square metre brings in with the old houses on it. They are paid for and cost
            // only what keeps them standing; but low rooms and crooked floors let for less.
            let (mut brings, mut ground) = (0.0, 0.0);
            for (k, h) in r.houses.iter_mut().enumerate() {
                let Some(b) = all.builds.get(h.build) else { continue };
                let plot = (b.floor_m2 + b.yard_m2).max(1.0);
                let life = b.parts.first().map_or(80.0, |p| p.years).max(30.0);
                let age = (year - h.built) as f64;
                let old = homes.iter().find(|x| x.build == h.build && x.storeys == h.storeys).map_or(0.0, |x| (room - x.warm as f64 - x.keep as f64 / x.rooms as f64) * x.rooms as f64);
                (brings, ground) = (brings + h.count as f64 * old * (1.0 - age / (2.2 * life)).max(0.15), ground + h.count as f64 * plot);
                let worn = maths::ease(0.5 * life, 2.6 * life, age) * 0.55;
                let gone = ((h.count as f64 * (worn * years / 60.0).min(0.9) + luck.nth(k as i64).unit()).floor() as u32).min(h.count);
                h.count -= gone;
                r.used_m = (r.used_m - gone as f64 * front(h)).max(0.0);
            }
            r.houses.retain(|h| h.count > 0);
            if ground <= 0.0 { continue; }
            let luck = luck.why("a whole piece of the street");
            let Some(new) = likely(self.a.all, homes, curve, r.saves, r.slope, rate, luck, habit, g) else { continue };
            let (is, was) = ((room - new.a_year(rate)) * new.rooms as f64 / new.plot_m2 as f64, (brings / ground).max(1e-6));
            if is <= was { continue; }
            let pieces = ANEW * years * (is / was).min(4.0) * r.front_m / new.front_m();
            for k in 0..(pieces + luck.unit()).floor() as i64 {
                // The oldest go first.
                r.houses.sort_by_key(|h| (h.built, h.build, h.storeys));
                let mut freed = 0.0;
                while freed < new.front_m() {
                    let Some(h) = r.houses.first_mut().filter(|h| h.built < before - 40) else { break };
                    freed += front(h);
                    h.count -= 1;
                    if h.count == 0 { r.houses.remove(0); }
                }
                r.used_m = (r.used_m - freed).max(0.0);
                if freed < new.front_m() * 0.8 { break; }
                let built = (year - (luck.why("in which year").nth(k).unit() * years) as i32).min(latest);
                r.used_m += new.front_m();
                r.houses.push(Houses { build: new.build, material: new.wall, built, storeys: new.storeys, count: 1, empty: 0, own: 0, owner: Party::Nobody, worn: [0; 2] });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(&mut self, i: usize, homes: &[Home], curve: &Curve, far: f64, rate: f64, at_once: f64, before: i32, year: i32, left: f64, luck: Chance) -> f64 { self.build_of(i, None, homes, curve, far, rate, at_once, before, year, left, luck) }

    /// Fills the free front of a street, a few houses at a time, each few of what paid best for
    /// whoever put them up. Gives the rooms that came of it.
    #[allow(clippy::too_many_arguments)]
    fn build_of(&mut self, i: usize, alike: Option<Home>, homes: &[Home], curve: &Curve, far: f64, rate: f64, at_once: f64, before: i32, year: i32, left: f64, luck: Chance) -> f64 {
        let g = self.a.g;
        let holds = self.rows[i].holds(far, self.laid[i].deep_m);
        let (saves, slope, deep) = (self.rows[i].saves, self.rows[i].slope, self.laid[i].deep_m);
        let luck = luck.why("the houses of a street").nth(i as i64);
        let habit = self.a.luck.why("the way of the town");
        let mut put = 0.0;
        for k in 0..200i64 {
            let free = holds - self.rows[i].used_m;
            if put >= left { break; }
            let luck = luck.nth(k);
            let Some(home) = alike.or_else(|| likely(self.a.all, homes, curve, saves, slope, rate, luck, habit, g)) else { break };
            // A street laid out for cottages has no room behind them for a block of flats.
            let home = if home.plot_m2 as f64 / home.front_m() > deep * 1.6 { homes.iter().filter(|h| h.plot_m2 as f64 / h.front_m() <= deep * 1.6).min_by(|a, b| (a.a_year(rate)).total_cmp(&b.a_year(rate))).copied().unwrap_or(home) } else { home };
            let fits = (free / home.front_m()).floor();
            if fits < 1.0 { break; }
            let go = luck.why("how many at once").between(0.4, 1.6) * at_once;
            let n = go.round().max(1.0).min(fits).min(((left - put) / home.rooms as f64).ceil());
            if n < 1.0 { break; }
            let built = (year - (luck.why("in which year").unit() * (year - before) as f64) as i32).min(self.a.day.year());
            let houses = Houses { build: home.build, material: home.wall, built, storeys: home.storeys, count: n as u32, empty: 0, own: 0, owner: Party::Nobody, worn: [0; 2] };
            let row = &mut self.rows[i];
            row.used_m += n * home.front_m();
            match row.houses.iter_mut().find(|h| h.build == houses.build && h.built == built && h.storeys == houses.storeys && h.material == houses.material) {
                Some(h) => h.count += houses.count,
                None => row.houses.push(houses),
            }
            put += n * home.rooms as f64;
        }
        put
    }

    // ------------------------------------------------------------ yards

    /// Finds ground for a church, a school or a works as the town stands.
    fn stake(&mut self, n: usize, y: &Yard) {
        let middle = self.heart.at;
        let luck = self.a.luck.why("a yard of its own").nth(self.kept.len() as i64);
        let reach = self.reach_m(0.9).max(120.0);
        // Where the same thing stands already: a second church is not put beside the first.
        let same: Vec<Spot> = self.kept.iter().filter(|k| k.1.what == y.what).map(|k| k.1.edge.middle()).collect();
        let by_water = |s: Spot| self.a.land.boats_within(s, 400.0).map_or(400.0, |b| b.1);
        let mut best: Option<(f64, Ring, Spot)> = None;
        // Not every street of a city is walked through: those that lie about where it is wanted.
        const WALKED: usize = 90;
        let off = |i: usize| {
            let at = self.laid[i].around.lo.toward(self.laid[i].around.hi, 0.5);
            let out = at.far(middle);
            match y.where_ {
                Where::Middle => out,
                Where::Quarter => (out - reach * 0.6).abs() - same.iter().map(|s| s.far(at)).fold(reach * 2.0, f64::min),
                Where::Edge => (out - reach * 1.05).abs(),
                Where::Water => (out - reach).max(0.0) * 0.3 + by_water(at) * 2.0,
            }
        };
        let mut order: Vec<(i64, usize)> = (0..self.laid.len()).map(|i| ((off(i) * 100.0) as i64, i)).collect();
        order.sort_unstable();
        order.truncate(WALKED);
        let order: Vec<usize> = order.into_iter().map(|o| o.1).collect();
        for shape in [1.7, 1.0] {
            let along = maths::sqrt(y.m2 * shape);
            let deep = y.m2 / along;
            for i in order.iter().copied() {
                let (l, r) = (&self.laid[i], &self.rows[i]);
                let long = l.line.length_m();
                let step = (along / 2.0).max(20.0);
                let mut m = (along / 2.0).min(long / 2.0);
                while m <= long - (along / 2.0).min(long / 2.0) + 0.1 {
                    for side in [1.0, -1.0] {
                        if r.plan == StreetPlan::Quay && y.where_ != Where::Water { continue; }
                        let Some((ring, gate)) = self.room().beside(i, m, side, along, deep) else { continue };
                        let at = ring.middle();
                        let out = at.far(middle);
                        let worth = match y.where_ {
                            Where::Middle => out - if r.plan == StreetPlan::Market { 150.0 } else { 0.0 },
                            Where::Quarter => (out - reach * 0.6).abs() - same.iter().map(|s| s.far(at)).fold(reach * 2.0, f64::min),
                            Where::Edge => (out - reach * 1.05).abs(),
                            Where::Water => (out - reach).max(0.0) * 0.3 + by_water(at) * 2.0,
                        };
                        // Houses that would have to go count for much.
                        let taken = r.used_m / r.front_m.max(1.0) * along * if y.where_ == Where::Middle { 0.6 } else { 2.0 };
                        let worth = worth + taken + luck.nth(i as i64).between(0.0, reach * 0.15);
                        if best.as_ref().is_none_or(|b| worth < b.0) { best = Some((worth, ring, gate)); }
                    }
                    m += step;
                }
            }
            if best.is_some() { break; }
        }
        let Some((_, edge, gate)) = best else { return };
        self.clear(&edge);
        self.shut.push(edge.clone());
        self.kept.push((n, OldYard { what: y.what, built: y.year, edge, gate }));
    }

    /// Takes away the houses that stood where an outline is staked, and with them their front.
    fn clear(&mut self, edge: &Ring) {
        for (i, m) in self.room().takes_front(edge) {
            let r = &mut self.rows[i];
            r.front_m = (r.front_m - m).max(0.0);
            // Whoever lived there has gone. The newest come down last.
            while r.used_m > r.front_m * 1.8 && !r.houses.is_empty() {
                let h = &mut r.houses[0];
                h.count -= 1;
                r.used_m -= self.a.all.builds.get(h.build).map_or(5.0, |b| land::plot_of(b).front_m);
                if h.count == 0 { r.houses.remove(0); }
            }
        }
    }

    // ------------------------------------------------------------ shops and offices

    /// Houses for clerks and counters go up where the ground is worth most, until there is floor
    /// for all of them. The next age finds the dearest corners taken and goes a little further out,
    /// and now and then puts something larger in the place of what its grandfathers built.
    #[allow(clippy::too_many_arguments)]
    fn set_up(&mut self, w: &premises::Wanted, homes: &[Home], curve: &Curve, rate: f64, before: i32, year: i32, luck: Chance) {
        /// Years after which such a house is as good as worn out for its trade.
        const SERVES_YEARS: f64 = 85.0;
        /// Of the places along a street that would do, those that nobody would sell.
        const NOT_FOR_SALE: f64 = 0.22;
        /// Metres of its foot, each way, for each storey.
        const FOOT_M: f64 = 2.5;
        /// No deeper than daylight and the plots of a block allow, in metres.
        const DEEPEST_M: f64 = 46.0;
        let g = self.a.g;
        let known_by = year - (w.behind)(year) as i32;
        let Some((_, hours)) = self.a.known.at(known_by) else { return };
        let kinds = premises::known(self.a.all, hours, &self.a.known.knew(known_by), rate, g);
        let (floor, at_once) = ((w.floor)(year), (w.at_once)(year));
        let is_shop = |all: &Catalogue, b: BuildId| all.builds.get(b).is_some_and(|b| b.kind == facts::BuildKind::Shop);
        let luck = luck.why("shops and offices");
        let when = |luck: Chance| (year - (luck.why("in which year").unit() * (year - before) as f64) as i32).min(self.a.day.year());
        // What the best house of flats would leave for the ground there. Whoever wants it for desks has
        // to give more.
        let let_out = 1.0 - g.get(&EMPTY_USUAL);
        let ground = |saves: f64| homes.iter().map(|h| ((curve.edge_room as f64 + saves) * let_out - h.a_year(rate)) * h.rooms as f64 / h.plot_m2 as f64).fold(curve.edge(), f64::max);
        let saves_at = |t: &Self, at: Spot| t.laid.iter().zip(&t.rows).filter(|(l, _)| l.around.grown(80.0).holds(at)).map(|(_, r)| r.saves).fold(0.0, f64::max);
        for k in 0..self.premises.len() {
            let p = &self.premises[k];
            let luck = luck.why("anew").nth(k as i64);
            if !luck.happens(((year - before) as f64 / SERVES_YEARS * maths::ease(25.0, 90.0, (year - p.built) as f64)).min(1.0)) { continue; }
            let Some(kind) = premises::best(&kinds, is_shop(self.a.all, p.what), ground(saves_at(self, p.gate)), luck, g) else { continue };
            let new = p.edge.area_m2() / kind.plot_m2(1.0);
            // Nobody pulls down what holds as much as the new one would.
            if new < p.floor_m2 * 1.25 { continue; }
            let built = when(luck);
            let p = &mut self.premises[k];
            (p.what, p.built, p.storeys, p.floor_m2) = (kind.build, built, kind.storeys.min(255) as u8, new);
        }
        let mut order: Vec<usize> = (0..self.rows.len()).filter(|i| self.rows[*i].plan != StreetPlan::Quay).collect();
        order.sort_by(|a, b| self.rows[*b].saves.total_cmp(&self.rows[*a].saves).then(a.cmp(b)));
        // Shops first: whoever sells to those who go by gives more for the corner than a clerk.
        for shop in [true, false] {
            let n = shop as usize;
            let mut left = floor[n] - self.premises.iter().filter(|p| is_shop(self.a.all, p.what) == shop).map(|p| p.floor_m2).sum::<f64>();
            let mut count = 0i64;
            'streets: for i in order.iter().copied() {
                let long = self.laid[i].line.length_m();
                let rent = ground(self.rows[i].saves);
                let mut m = 4.0;
                while m < long - 8.0 {
                    let mut step = 14.0f64;
                    for side in [1.0, -1.0] {
                        if left <= at_once[n] * 0.2 { break 'streets; }
                        let luck = luck.nth(i as i64 * 4096 + count + if shop { 1 << 40 } else { 0 });
                        count += 1;
                        if luck.why("not for sale").happens(NOT_FOR_SALE) { continue; }
                        let Some(kind) = premises::best(&kinds, shop, rent, luck, g) else { break 'streets };
                        // What goes up high needs a foot as broad: frames, stairs and lifts for a few
                        // rooms on each floor are not worth their cost.
                        let foot = maths::pow(FOOT_M * kind.storeys as f64, 2.0);
                        let mut m2 = kind.plot_m2((at_once[n] * luck.why("how large").around(1.0, 0.6)).min(left * 1.2)).max(foot);
                        // Where there is no room for all of it, for as much as there is.
                        for _ in 0..4 {
                            let deep = maths::sqrt(m2 * 0.9).clamp(14.0, DEEPEST_M);
                            if m2 < foot * 0.5 { break; }
                            let along = (m2 / deep).clamp(20.0, 95.0);
                            let at = m + along / 2.0;
                            if at + along / 2.0 < long - 3.0 {
                                if let Some((edge, gate)) = self.room().beside(i, at, side, along, deep) {
                                    let floor = along * deep / kind.plot_m2(1.0);
                                    self.clear(&edge);
                                    self.shut.push(edge.clone());
                                    self.premises.push(Premises { what: kind.build, built: when(luck), edge, gate, storeys: kind.storeys.min(255) as u8, floor_m2: floor });
                                    left -= floor;
                                    step = step.max(along + 3.0);
                                    break;
                                }
                            }
                            m2 *= 0.7;
                        }
                    }
                    m += step;
                }
            }
        }
    }
}

/// The house that somebody would most likely have built there.
#[allow(clippy::too_many_arguments)]
fn likely(all: &Catalogue, homes: &[Home], curve: &Curve, saves: f64, slope: f64, rate: f64, luck: Chance, habit: Chance, g: &Givens) -> Option<Home> {
    let let_out = 1.0 - g.get(&EMPTY_USUAL);
    let room = (curve.edge_room as f64 + saves) * let_out;
    let worth = |h: &Home, times: f64| {
        let steep = if slope > h.steepest as f64 { 0.3 * room } else { 0.0 };
        let gain = room - h.a_year(rate) * times - steep;
        // Where nothing is left over anywhere, what costs least is built.
        if gain > 0.0 { gain * h.rooms as f64 / h.plot_m2 as f64 } else { gain * 1.0e-3 }
    };
    // A town has a way of building: its masons have their hand in with brick, or its carpenters with
    // frames, and to have anything else put up costs more than the sum says. So whoever built it
    // reckoned mostly like his neighbours, about the kind of house, and one of planks does not
    // stand by itself among a thousand of brick. How many storeys it got was the ground's to say:
    // chance alone would set a house of four storeys among the cottages at the last field.
    let differ = |of: Chance, kind: BuildId, share: f64| of.why("how they reckoned").who(all.builds[kind].key).around(1.0, g.get(&DIFFER) * share);
    let mut best: Option<(f64, Home)> = None;
    for of_a_kind in homes.chunk_by(|a, b| a.build == b.build) {
        let Some(h) = of_a_kind.iter().max_by(|a, b| worth(a, 1.0).total_cmp(&worth(b, 1.0))) else { continue };
        // A company keeps to no custom of the town.
        let custom = if h.rooms as f64 >= g.get(&COMPANY_ROOMS) { 1.0 } else { differ(habit, h.build, g.get(&TOWNS_WAY)) };
        let worth = worth(h, custom * differ(luck, h.build, g.get(&OWN_WAY)));
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, *h)); }
    }
    best.map(|b| b.1)
}
