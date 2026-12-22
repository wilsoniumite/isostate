//! Where walls stand: yards, pits, and the plots along a street.
//!
//! What ground costs is asked where a line comes to a place, and from one place to the next
//! it may be three hundred metres. Among fields that is close enough, since they cost much
//! the same from end to end. A yard does not: a line would step over it and never know. So
//! the squares of the country in which anything with walls stands are marked beforehand,
//! and where a line comes through one of them the price is asked every few metres
//! ([`super::Case::price_along`]).

use super::pieces::{NOW, PLOTS_M};
use base::geo::Bounds;
use base::*;
use land::{Land, SiteUse};

const SQUARE_CM: i64 = 15_000;

pub(crate) struct Walls { lo: Spot, wide: i64, tall: i64, marked: Vec<bool> }

impl Walls {
    pub fn of(land: &Land, around: &Bounds) -> Walls {
        let count = |lo: i32, hi: i32| (hi as i64 - lo as i64).max(0) / SQUARE_CM + 1;
        let (wide, tall) = (count(around.lo.x, around.hi.x), count(around.lo.y, around.hi.y));
        let mut w = Walls { lo: around.lo, wide, tall, marked: vec![false; (wide * tall) as usize] };
        for id in land.sites_in(around, NOW) {
            let s = &land.sites[id];
            // A way is crossed, over or under it or on the level, and is no wall.
            if !matches!(s.what, SiteUse::Way(_)) { w.mark(&s.edge.bounds()); }
        }
        for id in land.streets_in(&around.grown(PLOTS_M), NOW) {
            let s = &land.streets[id];
            if s.houses.is_empty() { continue; }
            for part in s.line.0.windows(2) { w.mark(&Bounds::of(part).grown(PLOTS_M)); }
        }
        w
    }

    /// The squares that a box touches, as the first and last column and row.
    fn squares(&self, b: &Bounds) -> [i64; 4] {
        let at = |v: i32, lo: i32, count: i64| (v as i64 - lo as i64).div_euclid(SQUARE_CM).clamp(0, count - 1);
        [at(b.lo.x, self.lo.x, self.wide), at(b.hi.x, self.lo.x, self.wide), at(b.lo.y, self.lo.y, self.tall), at(b.hi.y, self.lo.y, self.tall)]
    }

    fn mark(&mut self, b: &Bounds) {
        let [x0, x1, y0, y1] = self.squares(b);
        for y in y0..=y1 {
            for x in x0..=x1 { self.marked[(y * self.wide + x) as usize] = true; }
        }
    }

    /// Do walls stand anywhere about a short stretch?
    pub fn near(&self, from: Spot, to: Spot) -> bool {
        let [x0, x1, y0, y1] = self.squares(&Bounds::of(&[from, to]));
        (y0..=y1).any(|y| (x0..=x1).any(|x| self.marked[(y * self.wide + x) as usize]))
    }
}
