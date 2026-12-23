//! How well a place suits something that lives, 0 to 1. Asked by everybody who has to know
//! what grows where: by the farmers for their fields, and by whoever settles an old country
//! and has to know how many its land feeds. With two answers to that, people would be put where
//! nobody can feed them.

use crate::Tract;
use base::*;
use facts::Limits;

/// Warmth and rain of a place, as far as something that grows asks for them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sky {
    /// Degrees of the coldest month and of the warmest, and months of ten degrees and more.
    pub coldest: f64,
    pub warmest: f64,
    pub warm_months: f64,
    pub rain_mm: f64,
    /// Months in which less rain falls, in millimetres, than twice their warmth (Gaussen).
    pub dry_months: f64,
}

impl Sky {
    pub fn over(t: &Tract) -> Sky {
        Sky {
            coldest: t.warmth_c.iter().fold(f64::MAX, |m, c| m.min(*c as f64)),
            warmest: t.warmth_c.iter().fold(f64::MIN, |m, c| m.max(*c as f64)),
            warm_months: t.warmth_c.iter().filter(|c| **c >= 10.0).count() as f64,
            rain_mm: t.rain_mm.iter().map(|r| *r as f64).sum(),
            dry_months: (0..12).filter(|m| t.rain_mm[*m] < 2.0 * t.warmth_c[*m]).count() as f64,
        }
    }
}

/// A pair of two noughts says nothing, and is no limit.
fn says(pair: [f64; 2]) -> bool { pair != [0.0; 2] }

/// 0 at either limit, 1 well inside, smooth between: a plant thins out near its edge.
fn within(x: f64, lo: f64, hi: f64, soft_lo: f64, soft_hi: f64) -> f64 {
    if x <= lo || x >= hi { return 0.0; }
    maths::ease(lo, lo + soft_lo, x) * maths::ease(hi, hi - soft_hi, x)
}

/// By warmth and rain.
pub fn climate_fit(l: &Limits, sky: &Sky) -> f64 {
    let cold = if says(l.coldest_month_c) { within(sky.coldest, l.coldest_month_c[0] - 1.0, l.coldest_month_c[1] + 1.0, 2.0, 2.0) } else { 1.0 };
    if cold <= 0.0 { return 0.0; }
    let long = maths::ease(l.warm_months - 2.0, l.warm_months, sky.warm_months);
    let dry = maths::ease(l.driest_months + 2.5, l.driest_months, sky.dry_months);
    cold * warm_fit(l, sky.warmest) * rain_fit(l, sky.rain_mm) * long * dry
}
pub fn warm_fit(l: &Limits, warmest: f64) -> f64 { if says(l.warmest_month_c) { within(warmest, l.warmest_month_c[0] - 1.0, l.warmest_month_c[1] + 1.0, 3.0, 3.0) } else { 1.0 } }
/// Falls away quickly near the least rain it can live on. So where rain is only just
/// enough a small lack ruins it, and no rule has to say which places are at risk.
pub fn rain_fit(l: &Limits, mm: f64) -> f64 { if says(l.rain_mm) { within(mm, l.rain_mm[0] * 0.85, l.rain_mm[1] * 1.15, l.rain_mm[0] * 0.5 + 10.0, l.rain_mm[1] * 0.3) } else { 1.0 } }
pub fn wet_fit(l: &Limits, wet: f64) -> f64 { if says(l.wetness) { within(wet, l.wetness[0] - 0.12, l.wetness[1] + 0.12, 0.15, 0.15) } else { 1.0 } }
pub fn steep_fit(l: &Limits, slope: f64) -> f64 { if l.steepest <= 0.0 { 1.0 } else { maths::ease(l.steepest * 1.2, l.steepest * 0.5, slope) } }
