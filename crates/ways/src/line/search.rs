//! The search over places and heights.
//!
//! The country between the two ends is strewn with places, and with those on old ways and
//! in streets that could be followed. A line that has come to a place stands there at some
//! height: on the ground, well below it, well above it, or on a ferry. For each of the four
//! the cheapest line is kept, together with its height and the way it was heading. Going on
//! it can keep its height, or follow the ground as fast as its steepest slope allows, or do
//! so gently; what holds it up on the way is priced metre by metre.

use super::bill::Cross;
use super::tracks::How;
use super::{CLOSE_M, Case};
use crate::ground::usual_deep;
use crate::given::*;
use crate::queue::{FAR, Queue, whole};
use crate::relief::{BEYOND, CELL_M, Look, Over, WET};
use base::*;
use std::cell::Cell;

/// A place on a line that was found.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    pub at: Spot,
    /// Height of the way, and of the ground.
    pub high: f64,
    pub ground: f64,
    /// Which old way it lies on, and how far along that.
    pub on: Option<(u32, f32)>,
    pub afloat: bool,
}

/// Where to look.
pub(crate) enum Within<'a> {
    /// Everywhere from which the way round is not absurd.
    Country,
    /// So many metres on either side of a line that was found before.
    Near(&'a [Mark], f64),
}

/// How long the way by any place looked at may be, there and on, as the crow flies.
pub(crate) fn country(far: f64) -> f64 { 1.7 * far + (0.3 * far).clamp(50.0, 1500.0) }

/// How the line stands at a place.
const ON: usize = 0;
const UNDER: usize = 1;
const ABOVE: usize = 2;
const AFLOAT: usize = 3;
const WAYS: usize = 4;

const NONE: u32 = u32::MAX;

/// More places than this in one box are a town.
const CROWD: u32 = 24;

pub(crate) struct Place {
    x: f64,
    y: f64,
    high: f64,
    wet: bool,
    /// The old way and how far along it. Next to it on the same one: before and after.
    on: Option<(u32, f32)>,
    beside: [u32; 2],
    /// The line has to come here at just this height.
    fixed: bool,
    /// The old way is in the water here, and one goes on along it. As long as one could change from a boat to another way out at sea, three
    /// ferries met in the middle of a bay, and no bridge could be built at the end of any of them.
    adrift: bool,
    /// What a square metre costs here, once somebody has asked; not a number until then.
    price: Cell<f64>,
}

impl Place {
    /// What ground costs here where the line follows nothing that is there. The square remembers what
    /// it told whoever asked first; a place comes up again with each of its neighbours, and
    /// remembers it for itself.
    fn price(&self, c: &Case) -> f64 {
        let known = self.price.get();
        if !known.is_nan() { return known; }
        let told = c.price(self.x, self.y);
        // The square writes it down less finely than it tells it the first time.
        self.price.set(told as f32 as f64);
        told
    }
}

/// The boxes in which the places are strewn, laid along the straight line from end to end.
struct Boxes {
    from: [f64; 2],
    along: [f64; 2],
    step_cm: f64,
    wide: usize,
    tall: usize,
    head: Vec<u32>,
    next: Vec<u32>,
    /// How many places lie in each, where boxes are so wide that only the lowest spot of the open country is looked at. Else nothing.
    many: Vec<u32>,
}

impl Boxes {
    fn box_of(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        let (dx, dy) = (x - self.from[0], y - self.from[1]);
        let u = (dx * self.along[0] + dy * self.along[1]) / self.step_cm;
        let v = (dy * self.along[0] - dx * self.along[1]) / self.step_cm;
        if !(u >= 0.0 && v >= 0.0) { return None; }
        let (i, j) = (u as usize, v as usize);
        (i < self.wide && j < self.tall).then_some((i, j))
    }
    fn middle(&self, i: usize, j: usize) -> (f64, f64) {
        let (u, v) = ((i as f64 + 0.5) * self.step_cm, (j as f64 + 0.5) * self.step_cm);
        (self.from[0] + u * self.along[0] - v * self.along[1], self.from[1] + u * self.along[1] + v * self.along[0])
    }
    fn put(&mut self, at: (usize, usize), place: u32) {
        let b = at.1 * self.wide + at.0;
        self.next.push(self.head[b]);
        self.head[b] = place;
        if let Some(n) = self.many.get_mut(b) { *n += 1; }
    }
    /// Do so many places lie there that nobody asks from each of them to every other?
    fn is_crowded(&self, i: usize, j: usize) -> bool { self.many.get(j * self.wide + i).is_some_and(|n| *n > CROWD) }
}

/// What lies between two neighbouring places. Kept and filled anew for each two.
#[derive(Default)]
pub(crate) struct Between {
    long: f64,
    heading: [f64; 2],
    /// The ground at each look, how steep it lies across the line, and pounds for a square
    /// metre of it.
    looks: Vec<(Look, f64, f64)>,
    rivers: Vec<(f64, f64, f64, bool)>,
    over: Vec<Over>,
    how: Option<How>,
    wet: bool,
}

/// What a piece of line costs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pounds {
    /// To build it.
    pub build: f64,
    /// That, and all it costs those who will use it for as long as it lasts.
    pub all: f64,
}

impl Pounds {
    pub const NO_WAY: Pounds = Pounds { build: 0.0, all: f64::INFINITY };
    /// Nothing has to be built.
    pub fn used(pounds: f64) -> Pounds { Pounds { build: 0.0, all: pounds } }
}

/// The cheapest line that stands at a place in one of the four ways, and what of its cost
/// went into building it.
#[derive(Clone, Copy)]
struct Come { cost: f64, spent: f64, high: f64, heading: [f64; 2], long: f64, from: u32, track: bool }

const NOT_YET: Come = Come { cost: f64::INFINITY, spent: 0.0, high: 0.0, heading: [0.0; 2], long: 0.0, from: NONE, track: false };

pub(crate) fn over(c: &Case, step: f64, within: &Within, last: bool) -> Option<Vec<Mark>> {
    let (places, boxes, [start, goal]) = strew(c, step, within, last)?;
    let bill = &c.bill;
    let worth = guessed_worth(c);
    // On an old way and on a ferry not even the bare way has to be laid. If the search took it
    // that it had, it would land at once wherever it can and never see the short way across.
    let free = c.tracks.iter().any(|t| t.how == How::There) || bill.ferry.is_some() && places.iter().any(|p| p.wet);
    let least = bill.least(free);
    let to = &places[goal as usize];
    let far = |p: &Place| maths::hypot(p.x - to.x, p.y - to.y) / geo::CM_IN_M;
    // The least that is still to come from a place at a height: the way there over the same places,
    // as much more of it as the climb takes at its steepest, and the climb. A line that has kept low is
    // always the cheaper one so far. Without this it would drive out every other at each place,
    // and could then not get up to a town on a hill.
    let still = free.then(|| bare_ways(c, &places, &boxes, goal));
    let left = |p: usize, high: f64| {
        let climb = (to.high - high).abs();
        still.as_ref().map_or_else(|| far(&places[p]) * least, |s| s[p]).max(climb / bill.steepest * least) + bill.hauled(climb)
    };
    // What may be spent, and what has to be spent on every metre still to come: the bare way
    // on the ground.
    let most = bill.ask.most * LOOKS_DEARER.value;
    let bare = if free { 0.0 } else { bill.metre };
    if far(&places[start as usize]) * bare > most { return None; }

    let mut come = vec![NOT_YET; places.len() * WAYS];
    let mut done = vec![false; come.len()];
    let mut queue: Queue<u32> = Queue::new();
    let (heading, long) = c.came.unwrap_or_default();
    come[start as usize * WAYS + ON] = Come { cost: 0.0, high: places[start as usize].high, heading, long, ..NOT_YET };
    queue.put(whole(left(start as usize, places[start as usize].high)), (start as usize * WAYS + ON) as u32);
    let mut b = Between::default();
    let end = loop {
        let (_, at) = queue.take()?;
        let at = at as usize;
        if std::mem::replace(&mut done[at], true) { continue; }
        let (p, stands) = (at / WAYS, at % WAYS);
        if p as u32 == goal { break at; }
        let here = come[at];
        let from = &places[p];
        let mut go = |q: u32, b: &mut Between| {
            let to = &places[q as usize];
            if !set_out(c, from, to, b) { return; }
            // Looking at the ground is most of the work, and most lines that come to a place are
            // dearer than one that came before. No metre costs less than the bare way on the
            // ground, or than going along it where it is there already or a ferry goes. Where even
            // that is too much, nobody has to look.
            let least = if b.how == Some(How::There) || bill.ferry.is_some() { b.long * bill.run } else { b.long * bill.metre + b.long * bill.run };
            let heights = if b.long < 1.0 || b.how == Some(How::There) || stands == AFLOAT { [f64::NAN; 3] } else { heights(c, here.high, to, b.long) };
            let gains = |way: usize| {
                let i = q as usize * WAYS + way;
                !done[i] && here.cost + least < come[i].cost
            };
            // On land it is the bare way at the least, though there may be a ferry elsewhere. What
            // is still to come is reckoned in, as it will be when the two are held against each other.
            let bare_way = b.long * bill.metre + b.long * bill.run;
            let on_land = |come: &[Come], high: f64, turn: f64| {
                let i = q as usize * WAYS + stands_at(c, high, to);
                !done[i] && here.cost + (least + turn) < come[i].cost && here.cost + (bare_way + turn) + left(q as usize, high) < come[i].cost + left(q as usize, come[i].high)
            };
            // And a ferry goes only where there is water.
            let by_ferry = || bill.ferry.is_some() && gains(if to.wet { AFLOAT } else { ON }) && (from.wet || to.wet || c.relief.may_be([from.x, from.y], [to.x, to.y], WET));
            let on_foot = |turn: f64| if b.how == Some(How::There) { gains(ON) } else { heights.iter().any(|h| !h.is_nan() && on_land(&come, *h, turn)) };
            // What the corner costs takes a while to say, so it is asked last.
            let turn = (b.long >= 1.0 && on_foot(0.0)).then(|| turning(c, &here, b));
            let in_vain = b.long >= 1.0 && (is_too_sharp(c, &here, b) || !turn.flatten().is_some_and(on_foot) && !by_ferry());
            if in_vain && only_asks_prices(c, from, to, last, b) { return; }
            if !look_between(c, from, to, last, b) { return; }
            let mut reach = |come: &mut [Come], way: usize, high: f64, pounds: Pounds| {
                let (cost, spent) = (here.cost + pounds.all, here.spent + pounds.build);
                let i = q as usize * WAYS + way;
                let all = cost + left(q as usize, high);
                if done[i] || !(all < come[i].cost + left(q as usize, come[i].high)) { return; }
                if spent + far(to) * bare > most { return; }
                // Whoever has saved a lock too many stands at the foot of the last bank and cannot get up. The lines that began to climb in time are dearer so far, and
                // would have been given up for his.
                if bill.locks && (places[goal as usize].high - high).abs() > far(to) * bill.steepest * 1.001 + 0.01 { return; }
                let key = whole(all);
                if key >= FAR { return; }
                let (heading, long) = if b.long < 1.0 { (here.heading, here.long) } else { (b.heading, b.long) };
                come[i] = Come { cost, spent, high, heading, long, from: at as u32, track: b.how.is_some() };
                queue.put(key, i as u32);
            };
            // Two old ways that meet at a node
            if b.long < 1.0 {
                if (to.high - here.high).abs() < 1.0 { reach(&mut come, stands, to.high, Pounds::used(0.0)); }
                return;
            }
            let Some(turn) = turn.unwrap_or_else(|| turning(c, &here, b)) else { return };
            if b.how == Some(How::There) {
                // Its locks are there too.
                reach(&mut come, ON, to.high, Pounds::used(turn + b.long * bill.run + bill.hauled(to.high - here.high)));
                return;
            }
            if stands != AFLOAT {
                for high in heights.into_iter().filter(|h| !h.is_nan()) {
                    let way = stands_at(c, high, to);
                    if !on_land(&come, high, turn) { continue; }
                    let Some(cost) = hold(c, b, here.high, high, worth) else { continue };
                    reach(&mut come, way, high, Pounds { all: cost.all + turn, ..cost });
                }
            }
            if let Some(ferry) = bill.ferry.filter(|_| (b.wet || from.wet || to.wet) && (stands == AFLOAT || (here.high - from.high).abs() < 3.0)) {
                // Paid and waited for once, where one goes on board.
                let (build, waits) = if stands == AFLOAT { (0.0, 0.0) } else { (ferry, bill.waits(Cross::Ferry, 0.0)) };
                reach(&mut come, if to.wet { AFLOAT } else { ON }, to.high, Pounds { build: build + b.long * bill.boats(), all: build + waits + b.long * bill.sails() });
            }
        };
        for q in from.beside {
            if q != NONE { go(q, &mut b); }
        }
        round(&boxes, &places, p as u32, &mut |q| go(q, &mut b));
    };

    let mut out = Vec::new();
    let mut at = end as u32;
    while at != NONE {
        let (come, place) = (&come[at as usize], &places[at as usize / WAYS]);
        out.push(Mark {
            at: Spot::new(place.x as i32, place.y as i32),
            high: come.high,
            ground: place.high,
            on: place.on,
            afloat: at as usize % WAYS == AFLOAT,
        });
        at = come.from;
    }
    out.reverse();
    (out.len() > 1).then_some(out)
}

/// Pounds that the way from each place to the end takes at the very least: over the same places, along
/// the old ways that lie there, but on ground on which nothing has to be dug, bought or crossed. It is
/// reckoned from the end outward and costs next to nothing beside a look at the ground. With it nobody
/// goes back over the hill for an old road that leads elsewhere. Where nothing lies there already the
/// straight line says as much.
fn bare_ways(c: &Case, places: &[Place], boxes: &Boxes, goal: u32) -> Vec<f64> {
    let bill = &c.bill;
    // Over water a ferry may cost less by the metre than laying the way does.
    let ferry = bill.ferry.map(|_| bill.boats()).filter(|b| *b < bill.metre);
    let mut out = vec![f64::INFINITY; places.len()];
    let mut queue: Queue<u32> = Queue::new();
    out[goal as usize] = 0.0;
    queue.put(0, goal);
    while let Some((key, p)) = queue.take() {
        let here = out[p as usize];
        if whole(here) < key { continue; }
        let from = &places[p as usize];
        let mut go = |q: u32| {
            let to = &places[q as usize];
            let long = maths::hypot(from.x - to.x, from.y - to.y) / geo::CM_IN_M;
            let mut metre = bill.metre;
            let mut far = long;
            if let (Some((t, x)), Some((u, y))) = (from.on, to.on) && t == u {
                far = (y as f64 - x as f64).abs().max(long);
                if c.tracks[t as usize].how == How::There { metre = 0.0; }
            }
            if let Some(boats) = ferry && (from.wet || to.wet || c.relief.may_be([from.x, from.y], [to.x, to.y], WET)) { metre = metre.min(boats); }
            // Two spots that are one, where old ways meet.
            if long < 1.0 { (metre, far) = (0.0, 0.0); }
            let sum = here + far * (metre + bill.run);
            if sum < out[q as usize] {
                out[q as usize] = sum;
                queue.put(whole(sum), q);
            }
        };
        for q in from.beside { if q != NONE { go(q); } }
        round(boxes, places, p, &mut go);
    }
    out
}

/// Every place to which one goes on from this one but by the old way on which it lies.
///
/// From afar one changes in a town from one old way to another where they meet, or over open country. Each of its lanes has a place at either end, however short it is, so in one box
/// of a kilometre and a half three hundred of them lie, and to ask of every two whether one gets across took a second for a single parish. A gap between two lanes of a town is seen from
/// close by. (Where nobody hopped from lane to lane out in the country either, one line in twelve came out dearer by a fifth.)
#[inline]
fn round(boxes: &Boxes, places: &[Place], p: u32, go: &mut impl FnMut(u32)) {
    let from = &places[p as usize];
    if from.adrift { return; }
    let Some((i, j)) = boxes.box_of(from.x, from.y) else { return };
    for dj in -2i64..=2 {
        for di in -2i64..=2 {
            // Two boxes straight on lies behind one box straight on.
            if di.abs().max(dj.abs()) == 2 && di.abs().min(dj.abs()) != 1 { continue; }
            let (x, y) = (i as i64 + di, j as i64 + dj);
            if x < 0 || y < 0 || x >= boxes.wide as i64 || y >= boxes.tall as i64 { continue; }
            let mut q = boxes.head[y as usize * boxes.wide + x as usize];
            let crowded = from.on.is_some() && (boxes.is_crowded(i, j) || boxes.is_crowded(x as usize, y as usize));
            while q != NONE {
                let same = from.on.is_some() && from.on.map(|o| o.0) == places[q as usize].on.map(|o| o.0);
                let hops = || { let to = &places[q as usize]; crowded && to.on.is_some() && maths::hypot(from.x - to.x, from.y - to.y) >= geo::CM_IN_M };
                if q != p && !same && !places[q as usize].adrift && !hops() { go(q); }
                q = boxes.next[q as usize];
            }
        }
    }
}

/// Puts out the places. Gives them, the boxes they lie in, and the two ends.
fn strew(c: &Case, step: f64, within: &Within, last: bool) -> Option<(Vec<Place>, Boxes, [u32; 2])> {
    let [from, to] = c.ends.map(|e| (e.at.x as f64, e.at.y as f64));
    let far_cm = c.far * geo::CM_IN_M;
    let along = [(to.0 - from.0) / far_cm, (to.1 - from.1) / far_cm];
    let step_cm = step * geo::CM_IN_M;
    let whole_way = country(c.far);
    // An ellipse round the two ends.
    let beyond = (whole_way - c.far) / 2.0 * geo::CM_IN_M;
    let aside = maths::sqrt((whole_way * whole_way - c.far * c.far).max(0.0)) / 2.0 * geo::CM_IN_M;
    let (wide, tall) = (((far_cm + 2.0 * beyond) / step_cm) as usize + 2, (2.0 * aside / step_cm) as usize + 2);
    let origin = [from.0 - beyond * along[0] + aside * along[1], from.1 - beyond * along[1] - aside * along[0]];
    let mut boxes = Boxes { from: origin, along, step_cm, wide, tall, head: vec![NONE; wide * tall], next: Vec::new(), many: if step >= 2.0 * CELL_M { vec![0; wide * tall] } else { Vec::new() } };

    let mut open = vec![false; wide * tall];
    match within {
        Within::Country => {
            for j in 0..tall {
                for i in 0..wide {
                    let (x, y) = boxes.middle(i, j);
                    let by = maths::hypot(x - from.0, y - from.1) + maths::hypot(x - to.0, y - to.1);
                    open[j * wide + i] = by <= whole_way * geo::CM_IN_M;
                }
            }
        }
        Within::Near(line, half) => {
            let round = (half / step).ceil() as i64;
            for w in line.windows(2) {
                let n = (w[0].at.far(w[1].at) / step).ceil().max(1.0) as i32;
                for k in 0..=n {
                    let s = w[0].at.toward(w[1].at, k as f64 / n as f64);
                    let Some((i, j)) = boxes.box_of(s.x as f64, s.y as f64) else { continue };
                    for dj in -round..=round {
                        for di in -round..=round {
                            if di * di + dj * dj > round * round { continue; }
                            let (x, y) = (i as i64 + di, j as i64 + dj);
                            if x >= 0 && y >= 0 && x < wide as i64 && y < tall as i64 { open[y as usize * wide + x as usize] = true; }
                        }
                    }
                }
            }
        }
    }

    let mut places: Vec<Place> = Vec::new();
    let mut ends = [0u32; 2];
    for (k, e) in c.ends.iter().enumerate() {
        ends[k] = places.len() as u32;
        let (x, y) = (e.at.x as f64, e.at.y as f64);
        places.push(Place { x, y, high: e.high, wet: false, on: None, beside: [NONE; 2], fixed: true, adrift: false, price: Cell::new(f64::NAN) });
        boxes.put(boxes.box_of(x, y)?, ends[k]);
    }
    // From afar the lowest spot of each box: whoever crosses a range looks for the pass, and
    // whoever goes up a valley for its floor.
    for j in 0..tall {
        for i in 0..wide {
            if !open[j * wide + i] { continue; }
            let (x, y) = boxes.middle(i, j);
            let mut best: Option<(bool, f64, f64, f64)> = None;
            let aside = 0.27 * step_cm;
            let tries: &[(f64, f64)] = if step >= 2.0 * CELL_M { &[(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] } else { &[(0.0, 0.0)] };
            for (dx, dy) in tries {
                let (x, y) = (x + dx * aside, y + dy * aside);
                let what = c.relief.what(x, y);
                if what & BEYOND != 0 { continue; }
                let (wet, high) = (what & WET != 0, c.relief.high(x, y));
                if best.is_none_or(|b| (wet, high) < (b.0, b.1)) { best = Some((wet, high, x, y)); }
            }
            if let Some((wet, high, x, y)) = best {
                boxes.put((i, j), places.len() as u32);
                places.push(Place { x, y, high, wet, on: None, beside: [NONE; 2], fixed: false, adrift: false, price: Cell::new(f64::NAN) });
            }
        }
    }
    for (t, track) in c.tracks.iter().enumerate() {
        // From afar a street is not seen.
        if track.how == How::Street && !last { continue; }
        let long = track.long();
        let n = (long / step).ceil().max(1.0) as usize;
        let mut stops: Vec<(f64, Option<Spot>)> = (0..=n).map(|k| (long * k as f64 / n as f64, None)).collect();
        // Where an end of the line lies on it, it can be left and joined just there.
        let line = Line(track.line.clone());
        for e in &c.ends {
            if let Some((_, along, _)) = line.nearest(e.at).filter(|x| x.2 <= 5.0) { stops.push((along, Some(e.at))); }
        }
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut before = NONE;
        for (along, just) in stops {
            let (s, level) = track.at(along);
            let adrift = just.is_none() && track.in_water(along);
            let s = just.unwrap_or(s);
            let (x, y) = (s.x as f64, s.y as f64);
            let at = boxes.box_of(x, y).filter(|(i, j)| open[j * wide + i]);
            let Some(at) = at else {
                before = NONE;
                continue;
            };
            let id = places.len() as u32;
            let high = level.unwrap_or_else(|| c.relief.high(x, y));
            boxes.put(at, id);
            places.push(Place { x, y, high, wet: false, on: Some((t as u32, along as f32)), beside: [before, NONE], fixed: track.how == How::There, adrift, price: Cell::new(f64::NAN) });
            if before != NONE { places[before as usize].beside[1] = id; }
            before = id;
        }
    }
    Some((places, boxes, ends))
}

/// Heights to which a line may go on from this one, as fast as its steepest slope allows. "Not
/// a number" stands where there is none to try.
fn heights(c: &Case, from: f64, to: &Place, long: f64) -> [f64; 3] {
    let most = long * c.bill.steepest;
    let toward = |share: f64| to.high.clamp(from - most * share, from + most * share);
    let tries = if to.fixed || c.bill.drapes {
        [to.high, f64::NAN, f64::NAN]
    } else if c.bill.kind.worn {
        // Wheels follow the ground. It takes a spade to keep one's height.
        [toward(1.0), f64::NAN, f64::NAN]
    } else {
        [toward(1.0), from, toward(0.4)]
    };
    let mut out = [f64::NAN; 3];
    for (k, high) in tries.into_iter().enumerate() {
        let twice = tries[..k].iter().any(|o| (o - high).abs() < 0.5);
        if twice || (high - from).abs() > most * 1.0001 { continue; }
        // Only on the ground does a line stand where it is meant to end.
        if to.fixed && stands_at(c, high, to) != ON { continue; }
        out[k] = high;
    }
    out
}

/// How a line stands that comes to a place at this height.
fn stands_at(c: &Case, high: f64, to: &Place) -> usize {
    let off = high - to.high;
    let deep = c.bill.kind.deepest_cut_m.max(4.0);
    if off < -deep.max(8.0) { UNDER } else if off > deep { ABOVE } else { ON }
}

/// How far it is from one place to another, which way it goes, and on what, if both lie on one
/// old way. False where the two are one spot and nothing leads from the one to the other.
fn set_out(c: &Case, a: &Place, b: &Place, out: &mut Between) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    out.long = maths::hypot(dx, dy) / geo::CM_IN_M;
    out.how = None;
    if out.long < 1.0 { return a.on.is_some() && b.on.is_some() || a.fixed || b.fixed; }
    out.heading = [dx / geo::CM_IN_M / out.long, dy / geo::CM_IN_M / out.long];
    if let (Some((t, x)), Some((u, y))) = (a.on, b.on)
        && t == u
    {
        // The way itself is longer than the straight line between two places on it.
        out.long = (y as f64 - x as f64).abs().max(out.long);
        out.how = Some(c.tracks[t as usize].how);
    }
    true
}

/// What ground costs at a place for a line that follows this, or nothing that is there.
fn price_at(c: &Case, on: Option<How>, p: &Place) -> f64 { if on.is_none() { p.price(c) } else { c.price_on(on, p.x, p.y) } }

/// What ground costs in a square is what it costs at the spot in it that is asked about first
/// ([`Case::price`]). So whoever does not look between two places still has to ask what a look
/// would have asked, or the next one hears another price. True where that is no more than the
/// two ends, which are then asked; false where somebody has to look all the same.
fn only_asks_prices(c: &Case, a: &Place, b: &Place, last: bool, out: &Between) -> bool {
    if out.how == Some(How::There) || !How::is_bought(out.how) { return true; }
    let spot = |p: &Place| Spot::new(p.x as i32, p.y as i32);
    if last && (out.how.is_some() || c.walls.near(spot(a), spot(b))) { return false; }
    let ends = [a, b].map(|p| price_at(c, out.how, p));
    !last || ends.iter().all(|p| p.is_finite())
}

/// Looks at the ground between two places from the one to the other of which somebody has
/// [`set_out`]. False where no line can go at all.
fn look_between(c: &Case, a: &Place, b: &Place, last: bool, out: &mut Between) -> bool {
    out.looks.clear();
    out.rivers.clear();
    out.wet = false;
    if out.long < 1.0 || out.how == Some(How::There) { return true; }
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let track = match (a.on, b.on) {
        (Some((t, x)), Some((u, y))) if t == u => Some((&c.tracks[t as usize], x as f64, y as f64)),
        _ => None,
    };
    // The ground of a made way that is there and of a street costs nothing.
    let on = out.how;
    let bought = How::is_bought(on);
    // Seen from afar a yard or a pit is only dear ground: a finer look finds the way round it.
    let dear = 3.0 * (c.bill.metre + c.bill.run) / c.bill.wide;
    let price = |p: &Place| {
        let price = price_at(c, on, p);
        if price.is_finite() || last { price } else { dear }
    };
    let ends = [price(a), price(b)];
    // Where no wall stands anywhere about the stretch it costs from the one end to the other what lies between.
    let walled = || c.walls.near(Spot::new(a.x as i32, a.y as i32), Spot::new(b.x as i32, b.y as i32));
    let open = track.is_none() && ends[0].is_finite() && ends[1].is_finite() && last && !walled();
    // An old way winds between two places on it. Among walls its own bends are gone along, or a
    // yard on one of them would be met only when the course is settled.
    let spot = |t: f64| match track {
        Some((track, x, y)) => track.at(maths::lerp(x, y, t)).0,
        None => Spot::new((a.x + dx * t) as i32, (a.y + dy * t) as i32),
    };
    let winds = last && bought && track.is_some() && c.walls.near(spot(0.0), spot(1.0));
    let each = if winds { 2.0 * CLOSE_M } else { CELL_M / 2.0 };
    let n = (out.long / each).ceil().clamp(1.0, if last { 400.0 } else { 16.0 }) as usize;
    for k in 0..n {
        let t = (k as f64 + 0.5) / n as f64;
        let mut look = c.relief.look(a.x + dx * t, a.y + dy * t);
        if look.what & BEYOND != 0 { return false; }
        // How steep the ground lies across the line.
        let mut side = (look.leans[0] * out.heading[1] - look.leans[1] * out.heading[0]).abs();
        if let Some((track, x, y)) = track {
            // On an old bed: whatever it lay on has been cut and filled already.
            if let Some(level) = track.at(maths::lerp(x, y, t)).1 {
                look.high = level;
                look.what = 0;
                side = 0.0;
            }
        }
        out.wet |= look.what & WET != 0;
        let land = if bought && open {
            maths::lerp(ends[0], ends[1], t)
        } else if bought && last {
            c.price_along(on, spot(k as f64 / n as f64), spot((k + 1) as f64 / n as f64), ends, t)
        } else {
            (ends[0] + ends[1]) / 2.0
        };
        out.looks.push((look, side, land));
    }
    // An old way has its bridges, and streets have them too, or end at the bank. But where carts have worn a track there may only be a ford.
    if let Some((track, x, y)) = track {
        out.rivers.extend(track.rivers_between(x, y).map(|(at, r)| (at, r.wide, r.deep, r.wades)));
    } else {
        c.relief.rivers(c.land, Spot::new(a.x as i32, a.y as i32), Spot::new(b.x as i32, b.y as i32), &mut out.over);
        for o in &out.over {
            let r = &c.land.reaches[o.reach];
            out.rivers.push((o.at, r.wide_m as f64 * o.slant, r.deep_m as f64, usual_deep(r) <= FORD_M.value));
        }
        // And whoever goes along in the bed of one is in the water at every look, as if he came over it there. The valley floor is the easiest
        // ground there is, and as long as this cost nothing roads ran for hundreds of metres in the river.
        if last && c.relief.may_be([a.x, a.y], [b.x, b.y], crate::relief::STREAM) {
            for k in 0..n {
                let t = (k as f64 + 0.5) / n as f64;
                if out.rivers.iter().any(|r| (r.0 - t).abs() * n as f64 <= 1.0) { continue; }
                let Some(r) = c.relief.bed_at(c.land, spot(t)).map(|r| &c.land.reaches[r]) else { continue };
                out.rivers.push((t, out.long / n as f64, r.deep_m as f64, usual_deep(r) <= FORD_M.value));
            }
        }
    }
    true
}

/// Is the corner sharper than any way can take, before one asks how sharp?
fn is_too_sharp(c: &Case, here: &Come, b: &Between) -> bool {
    if here.long <= 0.0 || (here.track && b.how.is_some()) { return false; }
    let cos = here.heading[0] * b.heading[0] + here.heading[1] * b.heading[1];
    cos < -0.9 || c.bill.tightest * half_turn(cos) > 0.5 * here.long.min(b.long)
}

/// The tangent of half the angle whose cosine this is.
fn half_turn(cos: f64) -> f64 { maths::sqrt(((1.0 - cos) / (1.0 + cos)).max(0.0)) }

/// What the corner at a place costs. None where the way cannot bend so sharply.
fn turning(c: &Case, here: &Come, b: &Between) -> Option<f64> {
    // From the first place it may go anywhere, and an old way has its own bends.
    if here.long <= 0.0 || (here.track && b.how.is_some()) { return Some(0.0); }
    let cos = here.heading[0] * b.heading[0] + here.heading[1] * b.heading[1];
    if cos < -0.9 { return None; }
    let half = half_turn(cos);
    if c.bill.tightest * half > 0.5 * here.long.min(b.long) { return None; }
    Some(c.bill.turn(2.0 * maths::atan2(half, 1.0)))
}

/// Pounds to lay the line from one height to the other and to use it. None where nothing
/// holds it.
fn hold(c: &Case, b: &Between, from: f64, to: f64, worth: f64) -> Option<Pounds> {
    let bill = &c.bill;
    // A track is trodden on the ground as it lies, and nobody evens out half a metre for a cart. Only where
    // it would be too steep something has to be dug.
    let treads = bill.kind.worn;
    let each = b.long / b.looks.len().max(1) as f64;
    // Where its locks stand is chosen along the finished course (`level`). Here a rise costs its part of one: with a whole lock for every thirty metres on which the
    // ground goes up a little nobody would ever come up a bank.
    let mut build = b.long * bill.metre + if bill.locks { bill.locked(LOCK_RISE_M.value) * (to - from).abs() / LOCK_RISE_M.value } else { 0.0 };
    let mut used = b.long * bill.run + bill.hauled(to - from);
    for (k, (look, side, land)) in b.looks.iter().enumerate() {
        let high = maths::lerp(from, to, (k as f64 + 0.5) / b.looks.len() as f64);
        let off = high - look.high;
        let off = if treads { (off.abs() - super::LEVEL_M).max(0.0).copysign(off) } else { off };
        build += each * bill.metre_at(off, *side, look, *land, worth).0;
    }
    for (at, wide, deep, wades) in &b.rivers {
        let high = maths::lerp(from, to, *at);
        let look = &b.looks[((at * b.looks.len() as f64) as usize).min(b.looks.len() - 1)].0;
        // Carts have worn the bank down to the ford.
        let (cost, by) = bill.over_river(if treads { 0.0 } else { high - look.high }, *wide, *deep, *wades)?;
        // Whatever holds the line on either side, under a river it is a tunnel.
        let cost = if by == Cross::Under { bill.tunnel?.at(look.high - high) * *wide } else { cost };
        let waits = bill.waits(by, *wide);
        build += cost - waits;
        used += waits;
    }
    build.is_finite().then_some(Pounds { build, all: build + used })
}

/// What a cube of earth is taken to be worth while the heights are not yet settled: half of
/// what bringing it would cost, since some of it will find a bank.
fn guessed_worth(c: &Case) -> f64 {
    let worth = 0.5 * c.bill.fill.min(c.bill.dig_soft());
    if worth.is_finite() { worth } else { 0.0 }
}

// ---------------------------------------------------------------- for pulling it straight

fn place_of(m: &Mark) -> Place {
    Place { x: m.at.x as f64, y: m.at.y as f64, high: m.ground, wet: m.afloat, on: m.on, beside: [NONE; 2], fixed: false, adrift: false, price: Cell::new(f64::NAN) }
}

/// Pounds from one mark straight to another, a corner apart. None where no line can go.
pub(crate) fn straight(c: &Case, a: &Mark, b: &Mark, between: &mut Between) -> Option<Pounds> {
    let (from, to) = (place_of(a), place_of(b));
    if !set_out(c, &from, &to, between) || !look_between(c, &from, &to, true, between) { return None; }
    if between.long < 1.0 || between.how == Some(How::There) { return Some(Pounds::used(between.long * c.bill.run)); }
    if (b.high - a.high).abs() > between.long * c.bill.steepest * 1.001 { return None; }
    if a.afloat || b.afloat { return Some(Pounds { build: between.long * c.bill.boats(), all: between.long * c.bill.sails() }); }
    hold(c, between, a.high, b.high, guessed_worth(c))
}

/// Pounds for the corner at the second of three marks. None where it is too sharp.
pub(crate) fn corner(c: &Case, a: &Mark, b: &Mark, d: &Mark) -> Option<f64> {
    let on_one = |p: &Mark, q: &Mark| matches!((p.on, q.on), (Some((t, _)), Some((u, _))) if t == u);
    if on_one(a, b) && on_one(b, d) { return Some(0.0); }
    let leg = |p: &Mark, q: &Mark| {
        let long = p.at.far(q.at);
        let (x, y) = ((q.at.x as f64 - p.at.x as f64) / geo::CM_IN_M, (q.at.y as f64 - p.at.y as f64) / geo::CM_IN_M);
        (long, if long > 0.0 { [x / long, y / long] } else { [0.0; 2] })
    };
    let ((l1, h1), (l2, h2)) = (leg(a, b), leg(b, d));
    if l1 < 1.0 || l2 < 1.0 { return Some(0.0); }
    let here = Come { heading: h1, long: l1, ..NOT_YET };
    turning(c, &here, &Between { long: l2, heading: h2, ..Between::default() })
}
