//! The net everything stands on: points strewn evenly over a ball without a pattern, each
//! joined to its neighbours. How it is made is in `strewing`, how values go from a coarse
//! net to a fine one in `carry`, how something spreads over it in `spread`.

pub(crate) mod arrow;
pub(crate) mod carry;
pub(crate) mod grain;
pub(crate) mod spread;
mod strewing;

use crate::{Net, Way};
use arrow::Arrow;
use base::Chance;
pub(crate) use strewing::LOT;

pub(crate) fn strew(radius_km: f64, spacing_km: f64, chance: Chance) -> Net { strewing::strew(radius_km, spacing_km, chance) }

/// The point nearest to a direction. The points are corners of a body without hollows,
/// and among its corners the one furthest out in any direction is found by going uphill
/// from corner to corner: there is no other hilltop to be caught on.
pub(crate) fn nearest(net: &Net, to: Way) -> usize {
    if net.is_empty() { return 0; }
    let to = arrow::of(to);
    net.nearest_from(to, strewing::guess(net, to))
}

impl Net {
    #[inline]
    pub(crate) fn arrow(&self, p: usize) -> Arrow { arrow::of(self.points[p]) }

    /// The point nearest to a direction, looked for from a point thought to be close.
    /// Where one starts changes how long it takes and not what is found.
    pub(crate) fn nearest_from(&self, to: Arrow, start: usize) -> usize {
        let mut at = start;
        let mut high = arrow::dot(self.arrow(at), to);
        loop {
            let mut next = at;
            for q in self.around(at) {
                let h = arrow::dot(self.arrow(*q as usize), to);
                if h > high {
                    high = h;
                    next = *q as usize;
                }
            }
            if next == at { return at; }
            at = next;
        }
    }

    pub(crate) fn nearest_to(&self, to: Arrow) -> usize { self.nearest_from(to, strewing::guess(self, to)) }

    /// Kilometres between neighbours, the usual of it.
    pub(crate) fn spacing_km(&self, radius_km: f64) -> f64 {
        let each = 4.0 * base::maths::PI * radius_km * radius_km / self.len().max(1) as f64;
        (each * 2.0 / 3f64.sqrt()).sqrt()
    }
}
