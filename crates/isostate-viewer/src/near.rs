//! What lies near a spot, found by the square it is in: boxes put down on a
//! grid, each in every square of it that it touches, so that a question asked
//! of a spot is asked of the few things near it and not of every one on the
//! map. The year's scenery asks such questions hundreds of thousands of times
//! (is this length of road over a canal? does this lane run into a whole
//! block?), and asked of everything the work grew as roads times canals.
//!
//! The things are numbered by the caller and come back lowest number first,
//! so a search through them finds what a search through the whole list in its
//! order finds, the first of two as near as each other included.

use bevy::math::Vec2;

/// Boxes on a grid of squares a `1 / per` of a cell of the map on a side.
pub struct Near {
    per: f32,
    w: usize,
    h: usize,
    squares: Vec<Vec<u32>>,
}

impl Near {
    /// An empty grid over a map of `w` by `h` cells, each cut into `per` by `per` squares.
    /// (What lies off the map is kept in the squares along its edge.)
    pub fn over(w: usize, h: usize, per: usize) -> Near {
        let (w, h) = ((w * per).max(1), (h * per).max(1));
        Near { per: per as f32, w, h, squares: vec![Vec::new(); w * h] }
    }

    fn square(&self, p: Vec2) -> (usize, usize) {
        // (a float cast to a whole number stops at nought and at the largest)
        (((p.x * self.per) as usize).min(self.w - 1), ((p.y * self.per) as usize).min(self.h - 1))
    }

    /// Put thing `i` down in the box from `lo` to `hi`. Things go in by rising number.
    pub fn put(&mut self, i: usize, lo: Vec2, hi: Vec2) {
        let ((x0, y0), (x1, y1)) = (self.square(lo), self.square(hi));
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.squares[y * self.w + x].push(i as u32);
            }
        }
    }

    /// Everything whose box may hold `p`, lowest number first: all whose box does, and some near by.
    pub fn at(&self, p: Vec2) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = self.square(p);
        self.squares[y * self.w + x].iter().map(|&i| i as usize)
    }

    /// Everything whose box may touch the box from `lo` to `hi`, each once, lowest number first.
    pub fn touching(&self, lo: Vec2, hi: Vec2, into: &mut Vec<usize>) {
        into.clear();
        let ((x0, y0), (x1, y1)) = (self.square(lo), self.square(hi));
        for y in y0..=y1 {
            for x in x0..=x1 {
                into.extend(self.squares[y * self.w + x].iter().map(|&i| i as usize));
            }
        }
        if (x0, y0) != (x1, y1) {
            into.sort_unstable();
            into.dedup();
        }
    }
}

/// Straight lengths (the year's roads, square to square) by the squares they come within `reach` of.
pub struct Lengths {
    pub all: Vec<(Vec2, Vec2)>,
    reach: f32,
    near: Near,
}

impl Lengths {
    pub fn new(all: Vec<(Vec2, Vec2)>, w: usize, h: usize, reach: f32) -> Lengths {
        let mut near = Near::over(w, h, 2);
        for (i, &(a, b)) in all.iter().enumerate() {
            // (a hair over, for the rounding of the distances measured to them)
            let out = Vec2::splat(reach + 1e-3);
            near.put(i, a.min(b) - out, a.max(b) + out);
        }
        Lengths { all, reach, near }
    }

    /// Every length that comes within `within` of a spot, and some further off, in the list's
    /// order. `within` is no more than the reach they were put down with.
    pub fn about(&self, p: Vec2, within: f32) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        debug_assert!(within <= self.reach);
        self.near.at(p).map(|i| self.all[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lengths and spots strewn over a map and past its edges: the grid finds
    /// every length a search through them all finds, in the same order.
    #[test]
    fn a_search_of_the_squares_finds_what_a_search_of_everything_does() {
        let u = |i: i32, s: i32| crate::world::hash2(i, s, 77) * 24.0 - 2.0;
        let all: Vec<(Vec2, Vec2)> = (0..400)
            .map(|i| {
                let a = Vec2::new(u(i, 1), u(i, 2));
                (a, a + Vec2::new(crate::world::hash2(i, 3, 77) * 3.0 - 1.5, crate::world::hash2(i, 4, 77) * 3.0 - 1.5))
            })
            .collect();
        let off = |p: Vec2, a: Vec2, b: Vec2| p.distance(a.lerp(b, ((p - a).dot(b - a) / a.distance_squared(b).max(1e-9)).clamp(0.0, 1.0)));
        let lengths = Lengths::new(all.clone(), 20, 20, 0.5);
        let mut boxes = Near::over(20, 20, 4);
        for (i, &(a, b)) in all.iter().enumerate() {
            boxes.put(i, a.min(b), a.max(b));
        }
        let mut got = Vec::new();
        for j in 0..2000 {
            let p = Vec2::new(u(j, 5), u(j, 6));
            let far: Vec<_> = all.iter().copied().filter(|&(a, b)| off(p, a, b) < 0.5).collect();
            let near: Vec<_> = lengths.about(p, 0.5).filter(|&(a, b)| off(p, a, b) < 0.5).collect();
            assert_eq!(far, near, "at {p}");
            let (lo, hi) = (p, p + Vec2::new(crate::world::hash2(j, 7, 77), crate::world::hash2(j, 8, 77)));
            boxes.touching(lo, hi, &mut got);
            assert!(got.is_sorted_by(|a, b| a < b));
            for (i, &(a, b)) in all.iter().enumerate() {
                if a.min(b).cmple(hi).all() && a.max(b).cmpge(lo).all() {
                    assert!(got.contains(&i), "length {i} touches the box at {p}");
                }
            }
        }
    }
}
