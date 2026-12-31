//! Looking for a line: the heart of this part.
//!
//! What is wanted is one line and its heights, the cheapest over the whole life of the way:
//! to build it, and to go along it for as long as it lasts. Both are in one sum, so a quiet
//! branch winds up a valley where a main line goes straight through the hill.
//!
//! 1. **A search over places and heights** ([`search`]). From each place the line goes on to
//!    those round it, no steeper than such a way can be, and pays for every metre what it
//!    takes to hold it at its height there ([`bill`]): nothing much on the ground, earth a
//!    little above or below it, then a viaduct or a tunnel. It climbs only as fast as it
//!    can, so before a steep hill it falls behind the ground and is inside; whether it had
//!    better have gone round is decided by the sum and by nothing else.
//! 2. **Again and again, closer.** First over the whole country between the two ends, with
//!    places some hundred metres apart and each at the lowest spot round about, where passes
//!    and fords are. Then only near the line that was found, with places a third as far
//!    apart, down to as fine as such a way can bend. A track that wheels wear is done as soon as
//!    it lies on the ground from end to end.
//! 3. **Pulled straight** ([`bends`]). Corners are shifted and dropped as long as that pays,
//!    and rounded with as wide a curve as there is room for.
//! 4. **Its level** ([`level`]). Along the finished line every height is chosen anew, the
//!    whole line at once, so that what the cuttings give goes into the banks.
//! 5. **What it is made of** ([`pieces`]): cuttings, banks, bridges, tunnels, locks, and the
//!    ground it takes from whom.
//!
//! What is there already is followed where that is cheaper ([`tracks`]). Boats and aircraft
//! have their own ways of going ([`afloat`]), and up a slope that is too steep for a train wagons go on a
//! rope ([`ropes`]). Yards and houses are gone round, unless they
//! are for sale and dearer to go round ([`walls`]).
//!
//! **Nobody surveys what nobody can pay.** Every line that is looked at carries with it what
//! has been spent on it, and is dropped when that, with the bare way from there to the end,
//! comes to more than `LineAsk::most`. When none is left the search is over, often before it
//! has begun. A line that is dearer to go along but cheaper to build can still be found in
//! place of the best one, as long as the two do not come through the same place.
//!
//! `LineAsk::use_km` is read as pounds, over the whole life, for every kilometre that the
//! line is longer: the worth of a tonne-kilometre times all the tonnes that will pass, and
//! `use_m_up` the same for every metre that has to be climbed, counting all that goes
//! either way.

mod afloat;
mod bends;
mod bill;
mod level;
mod pieces;
mod ropes;
mod search;
mod tracks;
mod walls;

use std::collections::BTreeMap;
use crate::relief::{BEYOND, CELL_M, Relief};
use crate::{LineAsk, LinePlan, LinePrices, Ways};
use base::geo::Bounds;
use base::*;
use bill::Bill;
use facts::{Catalogue, Medium};
use land::{Land, SiteUse};
use pieces::{NOW, PLOTS_M};
use std::cell::RefCell;
use tracks::{How, Track};
use walls::Walls;

/// Whatever is on the two ends of a line belongs to whoever asked: a gate stands on the edge
/// of a yard that nobody would sell.
const OWN_GROUND_M: f64 = 40.0;
/// What has walls has to lie so much further off than the edge of the way. `building` stakes out
/// the ground of a way with the same margin.
const MARGIN_M: f64 = 2.0;
/// Lower than this above the ground, or below it, a way is said to lie on it.
pub(crate) const LEVEL_M: f64 = 1.0;
/// Among walls the ground is looked at so closely.
pub(crate) const CLOSE_M: f64 = 15.0;

/// Everything the steps have to look at.
pub(crate) struct Case<'a> {
    pub ways: &'a Ways,
    pub land: &'a Land,
    pub relief: &'a Relief,
    pub bill: Bill<'a>,
    /// Of the leg that is looked at, and in the end of the whole line.
    pub ends: [End; 2],
    pub far: f64,
    /// Where the line has to go by. A corner there is rounded and not shifted.
    pub via: Vec<Spot>,
    /// How the leg before this one came to where they meet, and over how many metres. Nothing on
    /// rails turns round there: it goes on and round in a curve.
    pub came: Option<([f64; 2], f64)>,
    pub tracks: Vec<Track>,
    /// Lakes that people have made. The sheet does not know them.
    made: Vec<(Bounds, LakeId)>,
    walls: Walls,
    /// What ground costs where it has been asked, in squares some metres wide, and how wide.
    priced: RefCell<Priced>,
    square_cm: f64,
    /// Did the stretches that were priced last cut off the corner of a yard?
    cuts: std::cell::Cell<bool>,
    /// The yards that have been asked for: what their owners want for the whole of it, if they
    /// would sell.
    sells: RefCell<BTreeMap<SiteId, Option<f64>>>,
}

/// What ground costs, by row and column of its square. A search asks a million times about
/// some thousands of squares, so this is a plain table with open places: a square lies in the
/// first free place from the one its number points to. It is only asked by square and never
/// gone through, so the order in it is nobody's business.
#[derive(Default)]
struct Priced { places: Vec<Option<((i32, i32), f32)>>, many: usize }

impl Priced {
    /// Where a square lies, or the free place where it would.
    fn place(&self, key: (i32, i32)) -> usize {
        let mut at = Key(key.0 as u32 as u64).and(key.1 as u32 as u64).0 as usize & (self.places.len() - 1);
        while self.places[at].is_some_and(|p| p.0 != key) { at = (at + 1) & (self.places.len() - 1); }
        at
    }
    fn get(&self, key: (i32, i32)) -> Option<f32> {
        if self.places.is_empty() { return None; }
        self.places[self.place(key)].map(|p| p.1)
    }
    fn put(&mut self, key: (i32, i32), price: f32) {
        if self.many * 2 >= self.places.len() {
            // Always a power of two, and never more than half full.
            let more = vec![None; (self.places.len() * 2).max(1024)];
            for old in std::mem::replace(&mut self.places, more).into_iter().flatten() {
                let at = self.place(old.0);
                self.places[at] = Some(old);
            }
        }
        let at = self.place(key);
        if self.places[at].is_none() { self.many += 1; }
        self.places[at] = Some((key, price));
    }
    fn clear(&mut self) { *self = Priced::default(); }
}

/// Where a line begins or ends, and how high.
#[derive(Clone, Copy, Debug)]
pub(crate) struct End { pub at: Spot, pub high: f64 }

impl Case<'_> {
    /// Pounds for a square metre; more than anything where it cannot be had.
    pub fn price(&self, x_cm: f64, y_cm: f64) -> f64 {
        let square = |v: f64| (v / self.square_cm).floor() as i32;
        let key = (square(y_cm), square(x_cm));
        if let Some(p) = self.priced.borrow().get(key) { return p as f64; }
        let at = Spot::new(x_cm as i32, y_cm as i32);
        let drowned = self.made.iter().any(|(b, l)| b.holds(at) && self.land.lakes[*l].edge.holds(at));
        let own = self.ends.iter().any(|e| e.at.far(at) <= OWN_GROUND_M);
        let price = match self.bill.ground(at) {
            _ if drowned => f64::INFINITY,
            Some(p) if self.walls.near(at, at) => p * self.whole_yard(at),
            Some(p) => p,
            None if own => 0.0,
            None => f64::INFINITY,
        };
        self.priced.borrow_mut().put(key, price as f32);
        price
    }

    /// Nobody sells a strip out of the middle of his works. Whoever goes through a yard buys all of
    /// it, and what a square metre of the strip comes to is that much more: it is reckoned as if he
    /// went through from side to side.
    fn whole_yard(&self, at: Spot) -> f64 {
        let holds = |id: &SiteId| { let s = &self.land.sites[*id]; !matches!(s.what, SiteUse::Way(_)) && s.edge.holds(at) };
        let yard = self.land.sites_in(&Bounds::of(&[at]), NOW).into_iter().find(holds);
        yard.map_or(1.0, |id| (maths::sqrt(self.land.sites[id].edge.area_m2()) / self.bill.buys).max(1.0))
    }

    /// The same where the line follows this, or nothing that is there.
    pub fn price_on(&self, on: Option<How>, x_cm: f64, y_cm: f64) -> f64 {
        let free = !How::is_bought(on) || on == Some(How::Worn) && self.is_street(Spot::new(x_cm as i32, y_cm as i32));
        if free { 0.0 } else { self.price(x_cm, y_cm) }
    }

    /// Does an old track run between houses here? Nobody builds a house on a road that carts go
    /// along: where houses stand beside one it has become their street, and is as free as any
    /// other. Only a yard that somebody has laid across it is in the way.
    pub fn is_street(&self, at: Spot) -> bool {
        // What ground costs is kept by squares, and one that begins among the last gardens has
        // their price all over. So the street goes on for the breadth of a square.
        let beyond = 1.5 * self.square_cm / geo::CM_IN_M;
        let here = Bounds::of(&[at]);
        let round = here.grown(beyond);
        if !self.walls.near(round.lo, round.hi) { return false; }
        let lined = |id: StreetId| {
            let s = &self.land.streets[id];
            s.houses.iter().any(|h| h.count > 0) && s.line.nearest(at).is_some_and(|n| n.2 <= PLOTS_M + beyond)
        };
        let shut = |id: SiteId| {
            let s = &self.land.sites[id];
            !matches!(s.what, SiteUse::Way(_)) && s.edge.holds(at)
        };
        self.land.streets_in(&here.grown(PLOTS_M + beyond), NOW).into_iter().any(lined) && !self.land.sites_in(&here, NOW).into_iter().any(shut)
    }

    /// Pounds for the yards beside a stretch that it comes so near to that the way has no room: it
    /// takes no more than a corner of them, and has to buy them whole. None where one of them is not
    /// for sale, or the stretch runs through one that is not. At its own two ends the line may: a
    /// gate stands in a wall.
    fn corners_cut(&self, from: Spot, to: Spot) -> Option<f64> {
        let aside = self.bill.wide / 2.0 + MARGIN_M;
        let mut all = 0.0;
        for (id, at) in self.walls.yards(self.land, from, to, aside) {
            if self.ends.iter().any(|e| e.at.far(at) <= OWN_GROUND_M) { continue; }
            let edge = &self.land.sites[id].edge;
            let wants = *self.sells.borrow_mut().entry(id).or_insert_with(|| {
                let n = edge.0.len();
                let corner = |i: usize| Ring(vec![edge.0[i], edge.0[(i + 1) % n], edge.0[(i + 2) % n]]).middle();
                let inside = std::iter::once(edge.middle()).chain((0..n).map(corner)).find(|s| edge.holds(*s));
                inside.map_or(Some(0.0), |s| self.bill.ground(s).map(|m2| m2 * edge.area_m2()))
            });
            // Inside it every square metre has its price already.
            if !walls::enters(edge, from, to) { all += wants?; } else { wants?; }
        }
        if all > 0.0 { self.cuts.set(true); }
        Some(all)
    }

    /// Pounds for a square metre of a short stretch, the mean of it, and more than anything if a
    /// part of it cannot be had. `ends` were asked at the two ends of a longer stretch, on which
    /// this one lies so far from the first. In open country they will do; among walls it is
    /// asked again every few metres.
    pub fn price_along(&self, on: Option<How>, from: Spot, to: Spot, ends: [f64; 2], share: f64) -> f64 {
        let at = |t: f64| {
            let s = from.toward(to, t);
            self.price_on(on, s.x as f64, s.y as f64)
        };
        if self.walls.near(from, to) {
            // Along an old track the yards beside it leave it as much room as it had.
            let corners = if on != Some(How::Worn) && How::is_bought(on) { self.corners_cut(from, to) } else { Some(0.0) };
            let Some(corners) = corners else { return f64::INFINITY };
            let long = from.far(to);
            let n = (long / CLOSE_M).ceil().max(1.0) as i32;
            return (0..n).map(|i| at((i as f64 + 0.5) / n as f64)).sum::<f64>() / n as f64 + corners / (self.bill.buys * long.max(1.0));
        }
        // Where one of the ends cannot be had, what lies between still may.
        if ends[0].is_finite() && ends[1].is_finite() { maths::lerp(ends[0], ends[1], share) } else { at(0.5) }
    }
}

/// The cheapest line that can be had for what may be spent.
pub(crate) fn find(w: &Ways, land: &Land, all: &Catalogue, ask: &LineAsk, prices: &dyn LinePrices) -> Option<LinePlan> {
    // The search has given up long before this if it could see that nothing would do.
    let look = |closely: bool| look_for_from(w, land, all, ask, prices, None, closely);
    // A track that seemed to lie on the ground from end to end when he looked from afar may be steeper between two of its places than he gets up. Then he looks closer.
    let worn = all.way_kinds.get(ask.kind).is_some_and(|k| k.worn);
    let plain = look(false).or_else(|| if worn && !ask.rough { look(true) } else { None });
    let roped = ropes::with_rope(w, land, all, ask, prices, plain.as_ref());
    // Where the land falls faster than locks can follow each other the finder goes round in rings to make room
    // for them, and in the end under itself. Nobody digs such a canal, so there is none to be had there.
    let is_canal = all.way_kinds.get(ask.kind).is_some_and(|k| k.medium == Medium::Canal);
    roped.or(plain).filter(|plan| !(plan.guess > ask.most) && !(is_canal && ask.via.is_empty() && meets_itself(&plan.line)))
}

/// Does a line go twice through one place?
fn meets_itself(line: &Line) -> bool {
    let l = &line.0;
    (0..l.len().saturating_sub(1)).any(|i| {
        let here = Bounds::of(&[l[i], l[i + 1]]);
        (i + 2..l.len() - 1).any(|j| here.meets(&Bounds::of(&[l[j], l[j + 1]])) && base::geo::cross(l[i], l[i + 1], l[j], l[j + 1]))
    })
}

/// The same for a line that goes on from another piece, which came so to where it begins.
fn look_for_from(w: &Ways, land: &Land, all: &Catalogue, ask: &LineAsk, prices: &dyn LinePrices, came: Option<([f64; 2], f64)>, closely: bool) -> Option<LinePlan> {
    let kind = all.way_kinds.get(ask.kind)?;
    match kind.medium {
        Medium::Air => return afloat::by_air(land, ask),
        Medium::Sea => return afloat::by_lane(w, land, ask),
        // A river falls, a lake does not.
        Medium::River if kind.steepest <= 0.0 => return afloat::by_lane(w, land, ask),
        Medium::River => return afloat::by_river(w, land, kind, ask, prices),
        _ => {}
    }
    let mut points = vec![ask.from];
    for p in ask.via.iter().chain([&ask.to]) { if points[points.len() - 1].far(*p) >= 1.0 { points.push(*p); } }
    if points.len() < 2 { return None; }
    let legs: Vec<f64> = points.windows(2).map(|p| p[0].far(p[1])).collect();
    let (far, longest, shortest) = legs.iter().fold((0.0, 0.0f64, f64::INFINITY), |(all, most, least), l| (all + l, most.max(*l), least.min(*l)));
    let bill = Bill::new(all, ask, prices)?;
    let relief = w.relief(land);
    // As fine as such a way can bend, and no finer than the length of the line deserves. Nobody
    // sets out with a chain what carts wear for themselves: they turn off a furlong before.
    let deserves = far / if kind.worn { 60.0 } else { 200.0 };
    let finest = (0.5 * bill.tightest).max(deserves.clamp(12.0, 120.0)).min(shortest / 3.0);
    let around = Bounds::of(&points).grown(search::country(longest) / 2.0);
    let mut c = Case {
        ways: w,
        land,
        relief,
        ends: [ask.from, ask.to].map(|at| End { at, high: height_there(w, land, relief, at) }),
        far,
        via: points[1..points.len() - 1].to_vec(),
        came: None,
        tracks: tracks::near(w, land, all, ask, &bill, &around),
        walls: Walls::of(land, &around),
        made: land.lakes.iter().filter(|(_, p)| p.dam.is_some()).map(|(id, p)| (p.edge.bounds(), id)).filter(|(b, _)| b.meets(&around)).collect(),
        priced: RefCell::default(),
        square_cm: 1500.0,
        cuts: std::cell::Cell::new(false),
        sells: RefCell::new(BTreeMap::new()),
        bill,
    };

    // From each spot that it has to go by to the next.
    let (mut found, mut step) = (Vec::new(), finest);
    for (leg, far) in points.windows(2).zip(&legs) {
        c.ends = [leg[0], leg[1]].map(|at| End { at, high: height_there(w, land, relief, at) });
        c.far = *far;
        c.priced.borrow_mut().clear();
        c.came = if found.is_empty() { came } else { heading_at_end(&found, 4.0 * c.bill.tightest) };
        // Where there is no room to go round, on the tip of a headland, it turns as it can.
        let mut one = closer_and_closer(&c, finest, closely);
        if one.is_none() && c.came.take().is_some() { one = closer_and_closer(&c, finest, closely); }
        let (one, fine) = one?;
        step = fine;
        found.extend(one.into_iter().skip(usize::from(!found.is_empty())));
    }
    c.ends = [ask.from, ask.to].map(|at| End { at, high: height_there(w, land, relief, at) });
    c.far = far;
    c.square_cm = 1000.0;
    c.priced.borrow_mut().clear();
    let (found, from_there) = without_ends(&c, found)?;
    // Where it stops at a way that leads on, it has the height of that way.
    for i in 0..2 {
        if let Some(high) = from_there[i] {
            let m = if i == 0 { &found[0] } else { &found[found.len() - 1] };
            c.ends[i] = End { at: m.at, high };
        }
    }
    let corners = bends::settle(&c, found, step);
    // As wide a curve as there is room for; and if that runs into somebody's wall, or takes the
    // corner of a yard, as tight a one as such a way can take.
    let mut best: Option<LinePlan> = None;
    for easy in [crate::given::EASY_CURVE.value, 1.0] {
        c.cuts.set(false);
        let course = bends::round(&c, &corners, easy);
        let stations = level::stations(&c, &course);
        let cuts = c.cuts.get();
        let Some(levels) = level::choose(&c, &course, &stations) else { continue };
        let plan = pieces::plan(&c, &course, &stations, &levels);
        if best.as_ref().is_none_or(|b| plan.guess < b.guess) { best = Some(plan); }
        if !cuts { break; }
    }
    best
}

/// Which way a line goes at its end, looked at over so many metres.
fn heading_at_end(found: &[search::Mark], over_m: f64) -> Option<([f64; 2], f64)> {
    let last = found.last()?.at;
    let from = found.iter().rev().map(|m| m.at).find(|s| s.far(last) >= over_m).unwrap_or(found[0].at);
    let long = from.far(last);
    (long >= 1.0).then(|| ([(last.x as f64 - from.x as f64) / geo::CM_IN_M / long, (last.y as f64 - from.y as f64) / geo::CM_IN_M / long], long))
}

/// The search over the country between the two ends of a leg, and then again and again near the
/// line that was found; and how far apart the places lay at last.
///
/// Where wheels wear the way nobody looks closer than he has to. The ground is known every hundred and
/// fifty metres, so on a short way the first look need not be closer than that. If the track that it finds
/// lies on the ground from end to end and comes by all walls, it is one that a carter takes. Only where it
/// is steeper than he gets up, or a yard is in the way, he looks for the bends; and always if he is to look `closely`.
fn closer_and_closer(c: &Case, finest: f64, closely: bool) -> Option<(Vec<search::Mark>, f64)> {
    let worn = c.bill.kind.worn;
    let first = if worn { (c.far / 36.0).max((c.far / 20.0).min(CELL_M)) } else { c.far / 36.0 };
    // And he looks half as closely.
    let finest = if c.bill.ask.rough { finest * 2.0 } else { finest };
    let mut step = first.clamp(finest, finest.max(3000.0));
    let mut last = step <= finest * 1.2;
    // From afar neither streets nor single yards are seen, and one has to look again.
    let fine_for_carts = |step: f64| worn && !closely && step <= CELL_M;
    let careful = |step: f64, last: bool| !c.bill.ask.rough && (last || fine_for_carts(step));
    let lies = |found: &[search::Mark]| found.iter().all(|m| (m.high - m.ground).abs() <= LEVEL_M);
    let mut found = search::over(c, step, &search::Within::Country, careful(step, last));
    while !last && !(fine_for_carts(step) && found.as_ref().is_some_and(|f| lies(f))) {
        let before = step;
        step = (step / 3.0).max(finest);
        last = step <= finest * 1.2;
        // Close by, what was free country may turn out to be a yard. Then the line goes
        // round it, if need be by a wider bend.
        found = match &found {
            Some(line) => {
                let near = |half: f64| search::over(c, step, &search::Within::Near(line, half), careful(step, last));
                // The last look asks after every yard and is most of the work, and a line that was found with steps of three of its own lies no farther off than one of those.
                let first = if last { 1.2 } else { 2.2 };
                Some(near(before * first).or_else(|| near(before * 5.0))?)
            }
            None if worn => search::over(c, step, &search::Within::Country, careful(step, last)),
            None => return None,
        };
    }
    Some((found?, step))
}

/// The height at which a way has to begin at a spot: that of the way that is there, or of
/// the ground.
fn height_there(w: &Ways, land: &Land, relief: &Relief, at: Spot) -> f64 {
    let on = w
        .near()
        .links
        .meeting(&Bounds::of(&[at]).grown(5.0))
        .into_iter()
        .filter(|l| w.stands(*l) && !w.is_wild(w.links[*l].kind))
        .filter_map(|l| w.links[l].line.nearest(at).map(|n| (l, n.1, n.2)))
        .filter(|n| n.2 <= 5.0)
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    if let Some((l, along, _)) = on {
        let strip = w.links[l].strip();
        return strip.at(&strip.alongs(), along).1 as f64;
    }
    let ground = land.height(at) as f64;
    // Under water the land tells the bed, and one lands on what floats above it.
    if relief.what(at.x as f64, at.y as f64) & crate::relief::WET != 0 { ground.max(relief.high_at(at)) } else { ground }
}

/// Leaves out what is there already at either end: from there on the old way leads to the
/// place. Tells the height of the old way where the new one joins it. None when there is
/// nothing left to build.
fn without_ends(c: &Case, mut found: Vec<search::Mark>) -> Option<(Vec<search::Mark>, [Option<f64>; 2])> {
    let is_there = |t: u32| c.tracks[t as usize].how == How::There;
    let there = |a: &search::Mark, b: &search::Mark| match (a.on, b.on) {
        // Along one old way, or from one to the next where they meet.
        (Some((t, _)), Some((u, _))) => is_there(t) && is_there(u) && (t == u || a.at.far(b.at) < 1.0),
        _ => false,
    };
    let mut highs = [None; 2];
    // An end that lies on an old way stands there twice: for itself, and as a place on it.
    let twice = |a: &search::Mark, b: &search::Mark| a.on.is_none() && b.on.is_some() && a.at.far(b.at) < 1.0;
    if found.len() > 1 && twice(&found[0], &found[1]) { found.remove(0); }
    if found.len() > 1 && twice(&found[found.len() - 1], &found[found.len() - 2]) { found.pop(); }
    let joins = |m: &search::Mark| m.on.and_then(|(t, along)| c.tracks[t as usize].at(along as f64).1);
    while found.len() > 1 && there(&found[found.len() - 2], &found[found.len() - 1]) {
        found.pop();
        highs[1] = joins(&found[found.len() - 1]);
    }
    let lead = (0..found.len().saturating_sub(1)).take_while(|i| there(&found[*i], &found[*i + 1])).count();
    if lead > 0 {
        found.drain(..lead);
        highs[0] = joins(&found[0]);
    }
    (found.len() > 1).then_some((found, highs))
}

/// Is a spot outside the region?
pub(crate) fn beyond(relief: &Relief, x_cm: f64, y_cm: f64) -> bool { relief.what(x_cm, y_cm) & BEYOND != 0 }
