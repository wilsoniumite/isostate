//! The surface of the finished planet: which layer of the coarse net's columns lies open
//! at each point of the fine one.

use super::{Rocks, column};
use crate::net::LOT;
use crate::net::arrow::{add, times, unit};
use crate::net::carry::Carry;
use crate::net::grain::Grain;
use crate::work::Work;
use crate::{Layer, Net};
use base::*;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// How high folds stand from trough to crest where rock was folded hard.
    FOLDS_HIGH = 1100.0, "m", Unchecked, "the Jura and the ridges of Pennsylvania";
}

/// How the points of the fine net stand in the columns of the coarse one. A column begins
/// where the coarse ground lay; whatever is lower than that on the fine net has been cut
/// into it, and deeper layers lie open there.
pub(crate) struct Stands {
    /// Which column. Borders between two are ragged, since rock does not know the net.
    pub column: Vec<u32>,
    /// Height at which the columns begin.
    top: Vec<f64>,
    /// Folds bring deep layers up along their crests and take high ones down in the troughs
    /// between: metres to add to the depth.
    folds: Vec<f32>,
}

impl Stands {
    pub fn on(coarse: &Work, fine: &Net, carry: &Carry, fold: &[f32]) -> Stands {
        let radius = coarse.settings.radius_km;
        let net = &*coarse.net;
        let rag = Grain::new(coarse.chance.why("ragged rock"));
        let shove = 0.8 * net.spacing_km(radius) / radius;
        let bed: Vec<f64> = coarse.height.iter().zip(&coarse.loose_m).map(|(h, l)| h - l).collect();
        let fold: Vec<f64> = fold.iter().map(|f| *f as f64).collect();
        let strong = carry.plain(&fold);
        Stands {
            column: (0..fine.len())
                .into_par_iter()
                .with_min_len(LOT)
                .map(|p| {
                    let at = fine.arrow(p);
                    let off = rag.shove(times(at, radius / 7.0), 3, 0.6);
                    net.nearest_from(unit(add(at, times(off, shove))), carry.near[p] as usize) as u32
                })
                .collect(),
            top: carry.blend(net, fine, &bed),
            folds: (0..fine.len())
                .into_par_iter()
                .with_min_len(LOT)
                .map(|p| {
                    let hard = strong[p].min(1.2);
                    if hard < 0.04 { return 0.0; }
                    // Lines of one height on uneven ground run beside each other, bend
                    // round hollows and close: so do the crests of folds.
                    let km = times(fine.arrow(p), radius);
                    let way = rag.other(5).heap(times(km, 1.0 / 42.0), 3, 0.45) * 5.0;
                    (0.5 * FOLDS_HIGH.value * hard * maths::sin(maths::TAU * way)) as f32
                })
                .collect(),
        }
    }

    /// A net that stands in its own columns.
    pub fn itself(work: &Work) -> Stands {
        Stands {
            column: (0..work.net.len() as u32).collect(),
            top: work.height.iter().zip(&work.loose_m).map(|(h, l)| h - l).collect(),
            folds: vec![0.0; work.net.len()],
        }
    }

    /// The land has risen, and its columns with it.
    pub fn rise(&mut self, rises: &[f64], years: f64) {
        self.top.par_iter_mut().zip(rises).with_min_len(LOT).for_each(|(t, r)| *t += r * years);
    }
    /// The sea stands at another height, from which all is counted.
    pub fn sink(&mut self, metres: f64) {
        self.top.par_iter_mut().with_min_len(LOT).for_each(|t| *t -= metres);
    }

    /// How deep in its column the solid ground of a point lies.
    pub fn depth(&self, work: &Work, p: usize) -> f32 {
        ((self.top[p] - (work.height[p] - work.loose_m[p])) as f32 + self.folds[p]).max(0.0)
    }

    /// Metres taken off each column between the coarse ground and the finished one, the
    /// mean of all points that stand in it. So what lies open there is what the column begins
    /// with, as nearly as one column can say it.
    pub fn worn(&self, work: &Work, columns: usize) -> Vec<f32> {
        let mut sums = vec![(0.0f64, 0u32); columns];
        for (p, c) in self.column.iter().enumerate() {
            let s = &mut sums[*c as usize];
            s.0 += self.depth(work, p) as f64;
            s.1 += 1;
        }
        sums.iter().map(|(m, n)| if *n > 0 { (m / *n as f64) as f32 } else { 0.0 }).collect()
    }

    pub fn lay_bare(&self, work: &mut Work, columns: &[Vec<Layer>], rocks: &Rocks) {
        let open: Vec<RockId> = (0..self.column.len())
            .into_par_iter()
            .with_min_len(LOT)
            .map(|p| column::at_depth(&columns[self.column[p] as usize], self.depth(work, p)).map_or(RockId(0), |l| l.rock))
            .collect();
        work.sinks = open.par_iter().with_min_len(LOT).map(|r| rocks.sinks(*r)).collect();
        work.wears = open.par_iter().with_min_len(LOT).map(|r| rocks.wears(*r)).collect();
        work.rock = open;
    }
}
