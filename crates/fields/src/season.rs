//! What a season makes of a crop (design pages 4 and 5).
//!
//! A usual year is a middling one. Good years come about as often as bad ones, and bad ones go
//! deeper. Three things decide a harvest beside the ground it stands on.
//!
//! * **The edges of its range.** Where a crop has only just rain or warmth enough, a small lack
//!   ruins it. No rule has to say which places are at risk.
//! * **What it fears**, wherever it stands (`fears` in `facts/living/crops.toml`): hay a dry
//!   spring, oats a dry June, potatoes a wet August. So a drought takes the one and spares the
//!   other, and whoever sows several things is safer.
//! * **Luck**: rust and mildew, flies and slugs, one night's frost, hail, rain on the cut corn. Rain
//!   and warmth by the month explain about a third of how harvests swing, and this is the rest. Corn
//!   that is sown in the same half of the year has most of it together.
//!
//! Each of these is held against its own mean over all years that could be, so that over many years
//! a crop bears what `soil::bears` says of it. That mean is worked out once for each tract.

use crate::given::*;
use crate::lay::*;
use crate::plot::{DAYS, Slot, Stage};
use crate::sky::share;
use base::*;
use facts::{Anchor, Fear, Strays};

/// Where a bell with a spread of 1 is asked, and how much each answer weighs: enough for the mean
/// of anything smooth (Gauss and Hermite).
const ASKED: [(f64, f64); 7] = [
    (0.0, 0.457_142_857_142_857_1),
    (1.154_405_394_739_968, 0.240_123_178_605_012_7),
    (-1.154_405_394_739_968, 0.240_123_178_605_012_7),
    (2.366_759_410_734_541, 0.030_757_123_967_586_5),
    (-2.366_759_410_734_541, 0.030_757_123_967_586_5),
    (3.750_439_717_725_742, 0.000_548_268_855_972_2),
    (-3.750_439_717_725_742, 0.000_548_268_855_972_2),
];
pub fn mean(of: impl Fn(f64) -> f64) -> f64 { ASKED.iter().map(|(x, w)| w * of(*x)).sum() }

/// So much more or less than the usual rain counts as one, and so many degrees.
const HALF: f64 = 0.5;
const DEGREES: f64 = 2.0;

/// Numbers used for every crop on every tract, read once.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules {
    bends: f64,
    luck: f64,
    kin: f64,
    lasts: f64,
}
impl Rules {
    pub fn of(given: &Givens) -> Rules {
        Rules { bends: given.get(&FEAR_BENDS), luck: given.get(&CROP_LUCK), kin: given.get(&LUCK_OF_KIN).clamp(0.0, 1.0), lasts: given.get(&SKY_LASTS).clamp(0.0, 1.0) }
    }
    /// What is left of a crop when a season has gone `x` halves (or two degrees) to the side that it
    /// fears, 1 being what it is when nothing strays.
    fn left(&self, costs: f64, x: f64) -> f64 {
        let harm = (maths::exp(self.bends * x) - 1.0) / (maths::exp(self.bends) - 1.0).max(1e-6);
        maths::exp(maths::ln((1.0 - costs).max(1e-3)) * harm)
    }
    /// How far the mean warmth of some months strays, by how far each of them does.
    fn spread(&self, months: impl Iterator<Item = f64>) -> f64 {
        let (mut sum, mut squares, mut n) = (0.0, 0.0, 0.0);
        for s in months { (sum, squares, n) = (sum + s, squares + s * s, n + 1.0); }
        if n <= 0.0 { return 0.0; }
        maths::sqrt((self.lasts * sum * sum + (1.0 - self.lasts) * squares) / (n * n))
    }
}

/// Some months, one after another, the first of them counted from the first month of the game.
#[derive(Clone, Copy, Debug)]
struct Months { from: i64, long: i64 }
impl Months {
    fn each(self) -> impl Iterator<Item = i64> { self.from..self.from + self.long }
}

/// The year of one crop on one tract that ends with the reaping in a certain month.
#[derive(Clone, Copy, Debug)]
struct Season { sown: i64, reaped: i64, all: Months, summer: Months }

impl Season {
    fn of(p: &Place, crop: &CropLay, days: [u16; 2], reaped: i64) -> Season {
        let month = |day: u16| Day(day as i32).month().0 as i64;
        let long = if crop.waits > 0.0 { 12 } else { match (month(days[1]) - month(days[0])).rem_euclid(12) { 0 => 12, n => n } };
        let sown = reaped - long;
        let all = Months { from: reaped - long.min(11), long: long.min(11) + 1 };
        // What it lives through of the warmest months, or, if it is in before those, its last three.
        let hot = reaped - (reaped - p.hot as i64).rem_euclid(12);
        let (from, to) = if hot >= sown { (hot - 1, (hot + 1).min(reaped)) } else { (reaped - 2, reaped) };
        Season { sown, reaped, all, summer: Months { from: from.max(sown), long: to - from.max(sown) + 1 } }
    }
    fn when(&self, fear: &Fear) -> Months {
        let long = fear.months as i64;
        match fear.from {
            Anchor::Sown(after) => Months { from: self.sown + after as i64, long },
            Anchor::Reaped(before) => Months { from: self.reaped - before as i64 - long + 1, long },
        }
    }
}

/// The means of what rain and what warmth make of a crop on a tract, over all years.
pub fn means(rules: &Rules, p: &Place, crop: &CropLay, days: [u16; 2]) -> [f32; 2] {
    let s = Season::of(p, crop, days, 12_000 + Day(days[1] as i32).month().0 as i64);
    let falls = |long: i64, x: f64| share(x as f32, (p.swing as f64 / maths::sqrt(long as f64)) as f32) as f64;
    let strays = |w: Months| rules.spread(w.each().map(|m| p.strays[m.rem_euclid(12) as usize] as f64));
    let summer = strays(s.summer);
    let (fits_rain, fits_warmth) = (|share: f64| rain_fit(&crop.limits, p.rain_year as f64 * share), |more: f64| warm_fit(&crop.limits, p.warmest as f64 + more));
    // Each by itself; and beside it the months it goes by and how steeply it follows them, since two
    // that go by the same months fail and thrive together.
    let steep = |of: &dyn Fn(f64) -> f64, at: f64, by: f64| maths::ln(of(at + by).max(1e-3) / of(at - by).max(1e-3)) / (2.0 * by);
    let mut rain = vec![(mean(|x| fits_rain(falls(s.all.long, x))), s.all, steep(&fits_rain, 1.0, p.swing as f64 / maths::sqrt(s.all.long as f64)))];
    let mut warm = vec![(mean(|x| fits_warmth(summer * x)), s.summer, steep(&fits_warmth, 0.0, summer.max(0.1)))];
    for fear in &crop.fears {
        let w = s.when(fear);
        match fear.side {
            Strays::Dry | Strays::Wet => {
                let of = |share: f64| rules.left(fear.costs, off(fear.side, share, 0.0));
                rain.push((mean(|x| of(falls(w.long, x))), w, steep(&of, 1.0, p.swing as f64 / maths::sqrt(w.long as f64))));
            }
            Strays::Cold | Strays::Warm => {
                let of = |more: f64| rules.left(fear.costs, off(fear.side, 1.0, more));
                let spread = strays(w);
                warm.push((mean(|x| of(spread * x)), w, steep(&of, 0.0, spread.max(0.1))));
            }
        }
    }
    let square = |a: Months, b: Months, of: &dyn Fn(i64) -> f64| a.each().filter(|m| b.each().any(|n| n == *m)).map(|m| of(m) * of(m)).sum::<f64>() / (a.long * b.long).max(1) as f64;
    let falls_together = |a: Months, b: Months| square(a, b, &|_| p.swing as f64);
    let strays_together = |a: Months, b: Months| {
        let of = |m: i64| p.strays[m.rem_euclid(12) as usize] as f64;
        let mean = |w: Months| w.each().map(of).sum::<f64>() / w.long.max(1) as f64;
        rules.lasts * mean(a) * mean(b) + (1.0 - rules.lasts) * square(a, b, &of)
    };
    [joint(&rain, &falls_together), joint(&warm, &strays_together)].map(|x| x.max(1e-3) as f32)
}

/// The mean of several things multiplied, each with its own mean, its months and how steeply it
/// follows them, when it is known how far the means of two stretches of months stray together.
fn joint(each: &[(f64, Months, f64)], together: &dyn Fn(Months, Months) -> f64) -> f64 {
    let mut more = 0.0;
    for (n, a) in each.iter().enumerate() { for b in &each[n + 1..] { more += a.2 * b.2 * together(a.1, b.1); } }
    each.iter().map(|x| x.0).product::<f64>() * maths::exp(more.clamp(-0.5, 0.5))
}

/// How far a stretch of months has gone to a side, in halves of the usual rain or in two degrees.
fn off(side: Strays, rain: f64, warm: f64) -> f64 {
    match side {
        Strays::Dry => (1.0 - rain) / HALF,
        Strays::Wet => (rain - 1.0) / HALF,
        Strays::Cold => -warm / DEGREES,
        Strays::Warm => warm / DEGREES,
    }
}

/// How a season served a crop beside the mean of all years, and what did it most harm.
#[derive(Clone, Copy, Debug)]
pub struct Served {
    /// 1 is what it bears in the mean of many years.
    pub sky: f64,
    pub worst: Option<(Strays, f64)>,
}

/// `reaped` is the month in which it is ripe, `known` how far the weather can be known: whoever looks
/// at a field in May knows its April, and reckons that the rest will be as usual.
pub fn served(lay: &Lay, tract: usize, crop: usize, reaped: i64, known: f64, watered: f64) -> Served {
    let (rules, skies, p, c) = (&lay.seasons, &lay.sky, &lay.place[tract], &lay.crops[crop]);
    let (_, days) = lay.crop_at(tract, crop);
    let s = Season::of(p, c, days, reaped);
    let part = |m: i64| (known - m as f64).clamp(0.0, 1.0);
    let rain_of = |w: Months| w.each().map(|m| 1.0 + (skies.rain(p, m) as f64 - 1.0) * part(m)).sum::<f64>() / w.long.max(1) as f64;
    let warm_of = |w: Months| w.each().map(|m| (skies.warmth(p, m) * p.strays[m.rem_euclid(12) as usize]) as f64 * part(m)).sum::<f64>() / w.long.max(1) as f64;
    let means = lay.means_at(tract, crop);
    let edge = rain_fit(&c.limits, p.rain_year as f64 * rain_of(s.all));
    let heat = warm_fit(&c.limits, p.warmest as f64 + warm_of(s.summer));
    let (mut by_rain, mut by_warmth) = (edge / means[0] as f64, heat / means[1] as f64);
    let mut worst: Option<(Strays, f64)> = None;
    let mut takes = |side: Strays, left: f64| if worst.is_none_or(|w| left < w.1) { worst = Some((side, left)); };
    // At the edge of its range it is the lack of rain, or of warmth, that shows.
    let usual = [rain_fit(&c.limits, p.rain_year as f64), warm_fit(&c.limits, p.warmest as f64)].map(|x| x.max(1e-3));
    takes(if rain_of(s.all) < 1.0 { Strays::Dry } else { Strays::Wet }, maths::lerp(edge / usual[0], 1.0, watered));
    takes(if warm_of(s.summer) < 0.0 { Strays::Cold } else { Strays::Warm }, heat / usual[1]);
    for fear in &c.fears {
        let w = s.when(fear);
        let wet = matches!(fear.side, Strays::Dry | Strays::Wet);
        let left = if wet { rules.left(fear.costs, off(fear.side, rain_of(w), 0.0)) } else { rules.left(fear.costs, off(fear.side, 1.0, warm_of(w))) };
        if wet { by_rain *= left } else { by_warmth *= left }
        takes(fear.side, if wet { maths::lerp(left, 1.0, watered) } else { left });
    }
    // Its luck comes in with the season.
    let come = ((known - s.sown as f64) / (s.reaped - s.sown).max(1) as f64).clamp(0.0, 1.0);
    let year = reaped.div_euclid(12);
    let kin = LUCK_KINDS + crop;
    let luck = maths::sqrt(rules.kin) * skies.luck(p, c.kin as usize, year) as f64 + maths::sqrt(1.0 - rules.kin) * skies.luck(p, kin, year) as f64;
    let spread = rules.luck * come;
    let luck = maths::exp(luck * spread - 0.5 * spread * spread);
    Served { sky: maths::lerp(by_rain, 1.0, watered) * by_warmth * luck, worst: worst.filter(|w| w.1 < 0.97) }
}

/// Kinds of luck that several crops have together, before those that each has for itself: of what is
/// sown in autumn, of what is sown in spring, and of what stands for years.
pub const LUCK_KINDS: usize = 3;
pub fn kin(crop: &facts::Crop) -> u16 {
    if crop.waits_years > 0.0 || crop.hours.iter().all(|h| h.0 == facts::FieldWork::Hay) { 2 } else if crop.sown.0 >= 7 { 0 } else { 1 }
}
pub fn kinds(crops: impl Iterator<Item = Key>) -> Vec<Key> { ["sown in autumn", "sown in spring", "standing"].map(key_of).into_iter().chain(crops).collect() }

/// The month in which a crop is reaped that stands on a field on this day, or lay there last.
pub fn reaping(day: Day, s: &Slot) -> i64 {
    let since = (day.of_year() - s.reap as i32).rem_euclid(DAYS);
    let last = match s.stage {
        // Ripe, or ripening today.
        Stage::Ripe | Stage::Bare => true,
        Stage::Growing => since < 45 && s.days >= 30,
        Stage::Sowing => false,
    };
    (if last { day + (-since) } else { day + (DAYS - since) }).month_count() as i64
}
/// How far the months are over on a day, counted as [`served`] counts them.
pub fn known(day: Day) -> f64 { day.month_count() as f64 + day.through_month() }
/// The months that anybody may ask about on a day: the season that was over some weeks ago, and the
/// one that is to come.
pub fn asked(day: Day) -> [i64; 2] { [day.month_count() as i64 - 16, day.month_count() as i64 + 12] }
