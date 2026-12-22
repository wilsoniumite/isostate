//! The two scales of a graph: values, even or by ratio, with round marks; and time.

use base::{Day, Month};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub lo: f32,
    pub hi: f32,
    /// Equal steps are equal ratios.
    pub ratio: bool,
}

/// Where the marks stand, and what lies between two of them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Marks { pub at: Vec<f32>, pub step: f32 }

impl Scale {
    pub(crate) const UNIT: Scale = Scale { lo: 0.0, hi: 1.0, ratio: false };

    /// How far up a value lies: 0 at the foot, 1 at the top.
    pub(crate) fn share(&self, v: f32) -> f32 {
        if self.ratio {
            let (lo, hi) = (self.lo.max(f32::MIN_POSITIVE).ln(), self.hi.max(f32::MIN_POSITIVE).ln());
            if hi > lo { (v.max(f32::MIN_POSITIVE).ln() - lo) / (hi - lo) } else { 0.5 }
        } else if self.hi > self.lo {
            (v - self.lo) / (self.hi - self.lo)
        } else {
            0.5
        }
    }
    /// Can a value be drawn at all? By ratio, nothing at or below nought can.
    pub(crate) fn takes(&self, v: f32) -> bool { v.is_finite() && !(self.ratio && v <= 0.0) }
    /// Part of the way from one value to another, as this scale measures ways.
    pub(crate) fn between(&self, a: f32, b: f32, t: f32) -> f32 {
        if self.ratio && a > 0.0 && b > 0.0 { (a.ln() + (b.ln() - a.ln()) * t).exp() } else { a + (b - a) * t }
    }
}

/// The scale that shows everything between two values, and its marks: about as many as are
/// wanted, all round.
pub(crate) fn scale_for(lo: f32, hi: f32, ratio: bool, from_nought: bool, small: bool, wanted: f32) -> (Scale, Marks) {
    if ratio && lo > 0.0 {
        return by_ratio(lo, hi, small, wanted);
    }
    let (mut lo, mut hi) = (lo, hi);
    if from_nought {
        lo = lo.min(0.0);
        hi = hi.max(0.0);
    }
    if hi - lo <= f32::EPSILON * hi.abs().max(1.0) {
        // Nothing has moved. A flat line belongs in the middle, or at the top of what it is.
        let room = if hi == 0.0 { 1.0 } else { hi.abs() * 0.1 };
        hi += room;
        if !from_nought || lo != 0.0 {
            lo -= room;
        }
    }
    if small {
        // Its own least and most are the two numbers a small graph has.
        let room = (hi - lo) * 0.04;
        let scale = Scale { lo: if from_nought && lo == 0.0 { 0.0 } else { lo - room }, hi: hi + room, ratio: false };
        return (scale, Marks { at: vec![lo, hi], step: round_step((hi - lo) / 50.0) });
    }
    let step = round_step((hi - lo) / wanted.clamp(1.6, 6.0));
    let (first, last) = ((lo / step).floor(), (hi / step).ceil());
    let many = ((last - first) as i32).clamp(1, 40);
    let at = (0..=many).map(|n| (first + n as f32) * step).collect();
    (Scale { lo: first * step, hi: (first + many as f32) * step, ratio: false }, Marks { at, step })
}

/// 1, 2, 5, 10, 20, 50 and so on, or only the tens where those would be too many.
fn by_ratio(lo: f32, hi: f32, small: bool, wanted: f32) -> (Scale, Marks) {
    let rounds = |by: &[f32]| -> Vec<f32> {
        let from = lo.log10().floor() as i32 - 1;
        let to = hi.log10().ceil() as i32 + 1;
        (from..=to).flat_map(|p| by.iter().map(move |b| b * 10f32.powi(p))).collect()
    };
    let cut = |all: Vec<f32>| -> Vec<f32> {
        let first = all.iter().rposition(|v| *v <= lo * 1.0001).unwrap_or(0);
        let last = all.iter().position(|v| *v >= hi * 0.9999).unwrap_or(all.len() - 1).max(first + 1).min(all.len() - 1);
        all[first..=last].to_vec()
    };
    if small {
        let room = (hi / lo).max(1.05).powf(0.04);
        return (Scale { lo: lo / room, hi: hi * room, ratio: true }, Marks { at: vec![lo, hi], step: round_step(lo / 50.0) });
    }
    let mut at = cut(rounds(&[1.0, 2.0, 5.0]));
    if at.len() as f32 > wanted.max(3.0) + 1.0 {
        at = cut(rounds(&[1.0]));
    }
    let scale = Scale { lo: at[0], hi: at[at.len() - 1], ratio: true };
    // Over many powers of ten only every second or third is named.
    let each = (at.len() as f32 / wanted.max(3.0)).ceil().max(1.0) as usize;
    let step = at[0];
    (scale, Marks { at: at.into_iter().step_by(each).collect(), step })
}

/// The round number nearest above: 1, 2 or 5 and a power of ten.
pub(crate) fn round_step(rough: f32) -> f32 {
    if !(rough.is_finite() && rough > 0.0) {
        return 1.0;
    }
    let ten = 10f32.powi(rough.log10().floor() as i32);
    let by = rough / ten;
    ten * if by <= 1.0 { 1.0 } else if by <= 2.0 { 2.0 } else if by <= 5.0 { 5.0 } else { 10.0 }
}

/// The days that are named under a graph so wide (in points), and whether they are named by
/// month. Years are round ones: 1800, 1850, 1900.
pub(crate) fn day_marks(from: Day, to: Day, wide: f32) -> (Vec<Day>, bool) {
    let years = (to.0 - from.0) as f32 / 365.0;
    let first = from.year() + i32::from(from.of_year() > 0);
    let named = |step: i32| -> Vec<Day> {
        let start = first.div_euclid(step) * step + if first.rem_euclid(step) == 0 { 0 } else { step };
        (0..).map(|n| start + n * step).take_while(|y| *y <= to.year()).map(|y| Day::of(y, Month(0), 1)).filter(|d| *d <= to).collect()
    };
    if years >= 4.0 {
        let step = [1, 2, 5, 10, 20, 25, 50, 100, 200, 500].into_iter().find(|s| wide * *s as f32 / years >= 44.0).unwrap_or(1000);
        return (named(step), false);
    }
    let months = (to.month_count() - from.month_count()).max(1);
    let step = [1, 3, 6, 12].into_iter().find(|s| wide * *s as f32 / months as f32 >= 96.0).unwrap_or(12);
    let start = from.month_count() + i32::from(from.date().day > 1);
    let start = start.div_euclid(step) * step + if start.rem_euclid(step) == 0 { 0 } else { step };
    let days = (0..).map(|n| Day::of_month_count(start + n * step)).take_while(|d| *d <= to).collect();
    (days, true)
}
