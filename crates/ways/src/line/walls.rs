//! Where walls stand: yards, pits, and the plots along a street.
//!
//! What ground costs is asked where a line comes to a place, and from one place to the next
//! it may be three hundred metres. Among fields that is close enough, since they cost much
//! the same from end to end. A yard does not: a line would step over it and never know. So
//! the squares of the country in which anything with walls stands are marked beforehand,
//! and where a line comes through one of them the price is asked every few metres
//! ([`super::Case::price_along`]).
//!
//! Even so a line can cut off the corner of a yard between two askings, and then it cannot be
//! staked out, or goes under that corner in a tunnel. So a stretch is held against the
//! outlines themselves as well ([`Walls::yards`]).

use super::pieces::{NOW, PLOTS_M};
use base::geo::{self, Bounds, cross};
use base::*;
use land::{Land, SiteUse};

/// How wide a square is, as a power of two in centimetres: 41 metres, hardly more than a street with its
/// gardens on one side. Squares of 150 metres had half of what a lane was looked for on lie among walls,
/// though of the country only one part in fifty does. In a country so wide, in metres, that there would be
/// millions of them they are four times as wide.
const SQUARE: u32 = 12;
const WIDE_FROM_M: f64 = 25_000.0;

/// No way needs more room than this beside its middle: half of a motorway, and a margin.
const ROOM_M: f64 = 20.0;

pub(crate) struct Walls { lo: Spot, square: u32, wide: i64, tall: i64, marked: Vec<bool>, yards: Vec<(Bounds, SiteId)>, at: Vec<Vec<u32>> }

/// The yards themselves are found by larger squares, 655 metres wide.
const LARGE: u32 = 16;

impl Walls {
    pub fn of(land: &Land, around: &Bounds) -> Walls {
        let across = (around.hi.x as f64 - around.lo.x as f64).max(around.hi.y as f64 - around.lo.y as f64) / geo::CM_IN_M;
        let square = if across < WIDE_FROM_M { SQUARE } else { SQUARE + 2 };
        let count = |lo: i32, hi: i32| ((hi as i64 - lo as i64).max(0) >> square) + 1;
        let (wide, tall) = (count(around.lo.x, around.hi.x), count(around.lo.y, around.hi.y));
        let mut w = Walls { lo: around.lo, square, wide, tall, marked: vec![false; (wide * tall) as usize], yards: Vec::new(), at: Vec::new() };
        let row = w.larges(w.wide);
        w.at = vec![Vec::new(); (w.larges(w.tall) * row) as usize];
        for id in land.sites_in(around, NOW) {
            let s = &land.sites[id];
            // A way is crossed, over or under it or on the level, and is no wall.
            if matches!(s.what, SiteUse::Way(_)) { continue; }
            w.mark(&s.edge.bounds().grown(ROOM_M));
            let [x0, x1, y0, y1] = w.large(&s.edge.bounds());
            for y in y0..=y1 { for x in x0..=x1 { w.at[(y * row + x) as usize].push(w.yards.len() as u32); } }
            w.yards.push((s.edge.bounds(), id));
        }
        for id in land.streets_in(&around.grown(PLOTS_M), NOW) {
            let s = &land.streets[id];
            if s.houses.is_empty() { continue; }
            for part in s.line.0.windows(2) { w.mark(&Bounds::of(part).grown(PLOTS_M)); }
        }
        w
    }

    /// How many large squares as many small ones in a row make.
    fn larges(&self, count: i64) -> i64 { ((count << self.square) >> LARGE) + 1 }

    /// The same for the large squares in which the yards are found.
    fn large(&self, b: &Bounds) -> [i64; 4] {
        let at = |v: i32, lo: i32, count: i64| ((v as i64 - lo as i64) >> LARGE).clamp(0, self.larges(count) - 1);
        [at(b.lo.x, self.lo.x, self.wide), at(b.hi.x, self.lo.x, self.wide), at(b.lo.y, self.lo.y, self.tall), at(b.hi.y, self.lo.y, self.tall)]
    }

    /// The squares that a box touches, as the first and last column and row.
    fn squares(&self, b: &Bounds) -> [i64; 4] {
        let at = |v: i32, lo: i32, count: i64| ((v as i64 - lo as i64) >> self.square).clamp(0, count - 1);
        [at(b.lo.x, self.lo.x, self.wide), at(b.hi.x, self.lo.x, self.wide), at(b.lo.y, self.lo.y, self.tall), at(b.hi.y, self.lo.y, self.tall)]
    }

    fn mark(&mut self, b: &Bounds) {
        let [x0, x1, y0, y1] = self.squares(b);
        for y in y0..=y1 {
            for x in x0..=x1 { self.marked[(y * self.wide + x) as usize] = true; }
        }
    }

    /// The yards to which a stretch comes nearer than so much, each with the spot on the stretch
    /// at which it does. In the order in which the yards were listed: whoever adds up what they cost has the same sum.
    ///
    /// Asked sixty thousand times for one lane. As long as each went through all yards of the country round about, a parish took a second to hear that its lane was not worth it.
    pub fn yards<'a>(&'a self, land: &'a Land, from: Spot, to: Spot, aside_m: f64) -> impl Iterator<Item = (SiteId, Spot)> + 'a {
        let round = Bounds::of(&[from, to]).grown(aside_m);
        let [x0, x1, y0, y1] = self.large(&round);
        let row = self.larges(self.wide);
        let mut near: Vec<u32> = Vec::new();
        for y in y0..=y1 { for x in x0..=x1 { near.extend(self.at[(y * row + x) as usize].iter().filter(|n| self.yards[**n as usize].0.meets(&round))); } }
        if near.len() > 1 { near.sort_unstable(); near.dedup(); }
        near.into_iter().map(|n| &self.yards[n as usize]).filter_map(move |y| Some((y.1, comes_near(&land.sites[y.1].edge, from, to, aside_m)?)))
    }

    /// Do walls stand anywhere about a short stretch?
    pub fn near(&self, from: Spot, to: Spot) -> bool {
        let [x0, x1, y0, y1] = self.squares(&Bounds::of(&[from, to]));
        (y0..=y1).any(|y| (x0..=x1).any(|x| self.marked[(y * self.wide + x) as usize]))
    }
}

/// Does the middle of a stretch come into an outline?
pub(crate) fn enters(edge: &Ring, from: Spot, to: Spot) -> bool {
    edge.holds(from) || edge.holds(to) || (0..edge.0.len()).any(|i| cross(from, to, edge.0[i], edge.0[(i + 1) % edge.0.len()]))
}

/// Where a stretch runs into an outline, or passes it nearer than so much.
fn comes_near(edge: &Ring, from: Spot, to: Spot, aside_m: f64) -> Option<Spot> {
    if edge.holds(from) { return Some(from); }
    let stretch = Line(vec![from, to]);
    let mut best: Option<(f64, Spot)> = None;
    let mut take = |far: f64, at: Spot| if far < aside_m && best.is_none_or(|b| far < b.0) { best = Some((far, at)); };
    for (i, p) in edge.0.iter().enumerate() {
        let q = edge.0[(i + 1) % edge.0.len()];
        if cross(from, to, *p, q) {
            // How far the two ends lie from the wall, on either side of it, says where.
            let (a, b) = (from.side(*p, q).unsigned_abs() as f64, to.side(*p, q).unsigned_abs() as f64);
            take(0.0, from.toward(to, if a + b > 0.0 { a / (a + b) } else { 0.5 }));
        }
        // Where they do not cross, one of the four ends is the nearest.
        if let Some(n) = stretch.nearest(*p) { take(n.2, n.0); }
        let wall = Line(vec![*p, q]);
        for end in [from, to] { if let Some(n) = wall.nearest(end) { take(n.2, end); } }
    }
    best.map(|b| b.1)
}
