//! The weather of each month (design page 4, "Weather from year to year").
//!
//! Every month is drawn afresh, for the whole region and for each of its districts. What is drawn
//! for the region is the larger part, so districts are mostly alike, and now and then the whole
//! country has a bad year at once. A wet May says nothing about June. Warmth has a small part that
//! lasts from one late autumn to the next, and that is all that a month remembers.
//!
//! A district is a stretch of country about thirty kilometres across. A tract mixes the skies of
//! the two districts nearest to it, so no line can be seen where one sky ends.
//!
//! Nothing here is remembered. The months of a game can be worked out from its number alone, those
//! that are over and those that are to come, and `iso-run harvests` does so without living a day.
//! What stands here is a table of the months somebody has just asked for.
//!
//! How far rain strays from the usual depends on the climate. Where little falls, it falls
//! unevenly. What a season does to a crop stands in [`crate::season`].

use crate::given::*;
use crate::lay::Place;
use base::*;

/// The months of some seasons over each district, all with a spread of 1, and the luck that crops
/// have in them.
#[derive(Clone, Debug, Default)]
pub struct Skies {
    /// Month and year (counted from the first of the game) in which the tables begin, and how many
    /// months and years they have.
    first: [i64; 2],
    long: [usize; 2],
    /// By place and month. Place 0 is the region, the others are its districts.
    rain: Vec<f32>,
    warm: Vec<f32>,
    /// By kind of luck, place and year.
    luck: Vec<f32>,
    places: usize,
    /// How much of a place's straying is the region's and how much its district's own.
    all: f32,
    own: f32,
    /// What the tables were made with.
    of: Option<(Chance, u64)>,
}

impl Skies {
    /// Makes the tables reach from one month to another, if they do not. `kinds` are those who have
    /// luck of their own.
    pub fn reach(&mut self, chance: Chance, given: &Givens, districts: usize, kinds: &[Key], from: i64, to: i64) {
        let shared = given.get(&SKY_SHARED).clamp(0.0, 1.0);
        let lasts = given.get(&SKY_LASTS).clamp(0.0, 1.0);
        let made = Some((chance, base::keep::fingerprint(&[shared.to_le_bytes(), lasts.to_le_bytes(), (kinds.len() as u64).to_le_bytes(), (districts as u64).to_le_bytes()].concat())));
        let years = [from.div_euclid(12), to.div_euclid(12)];
        let long = [(to - from + 1).max(1) as usize, (years[1] - years[0] + 1).max(1) as usize];
        if self.of == made && self.first == [from, years[0]] && self.long == long { return; }
        let sky = chance.why("sky");
        // The region is a place like the others, with a name of its own.
        let places: Vec<Chance> = std::iter::once(sky.why("region")).chain((0..districts).map(|d| sky.who(key_of("district").and(d as u64)))).collect();
        let (year, month) = (maths::sqrt(lasts), maths::sqrt(1.0 - lasts));
        let months = |what: &str, slow: f64, quick: f64| -> Vec<f32> {
            let mut out = Vec::with_capacity(places.len() * long[0]);
            for place in &places {
                let c = place.why(what);
                for m in from..=to {
                    // The year of the weather turns with November.
                    let of_year = if slow > 0.0 { slow * c.why("year").nth((m + 2).div_euclid(12)).bell() } else { 0.0 };
                    out.push((of_year + quick * c.why("month").nth(m).bell()) as f32);
                }
            }
            out
        };
        let rain = months("rain", 0.0, 1.0);
        let warm = months("warmth", year, month);
        let mut luck = Vec::with_capacity(kinds.len() * places.len() * long[1]);
        for kind in kinds {
            for place in &places {
                let c = place.why("luck").who(*kind);
                luck.extend((years[0]..=years[1]).map(|y| c.nth(y).bell() as f32));
            }
        }
        *self = Skies { first: [from, years[0]], long, rain, warm, luck, places: places.len(), all: maths::sqrt(shared) as f32, own: maths::sqrt(1.0 - shared) as f32, of: made };
    }

    /// What a tract has of a table, `at` being the column.
    #[inline]
    fn mixed(&self, list: &[f32], long: usize, at: usize, p: &Place) -> f32 {
        let of = |place: usize| list.get(place * long + at).copied().unwrap_or(0.0);
        let [a, b] = p.under.map(|d| of(d as usize + 1));
        // Between two draws the spread is narrower than of either; this makes up for it.
        let even = 1.0 / maths::sqrt((p.mix * p.mix + (1.0 - p.mix) * (1.0 - p.mix)) as f64) as f32;
        self.all * of(0) + self.own * (a + (b - a) * p.mix) * even
    }
    fn column(&self, month: i64) -> usize { (month - self.first[0]).clamp(0, self.long[0] as i64 - 1) as usize }

    /// The rain of a month beside the usual one there.
    #[inline]
    pub fn rain(&self, p: &Place, month: i64) -> f32 { share(self.mixed(&self.rain, self.long[0], self.column(month), p), p.swing) }
    /// How far the warmth of a month strays, in spreads.
    #[inline]
    pub fn warmth(&self, p: &Place, month: i64) -> f32 { self.mixed(&self.warm, self.long[0], self.column(month), p) }
    /// The luck of a year.
    pub fn luck(&self, p: &Place, kind: usize, year: i64) -> f32 {
        let at = (year - self.first[1]).clamp(0, self.long[1] as i64 - 1) as usize;
        let list = &self.luck[(kind * self.places * self.long[1]).min(self.luck.len())..];
        self.mixed(list, self.long[1], at, p)
    }
}

/// So much of the usual rain falls when it strays by `far` spreads where the spread is `swing`.
///
/// The bell is bent so that it never falls below nought, has the usual rain for its mean and more
/// dry months than wet ones, as real months are (Wilson and Hilferty 1931).
#[inline]
pub fn share(far: f32, swing: f32) -> f32 {
    let third = swing / 3.0;
    let x = (1.0 - third * third + third * far).max(0.0);
    x * x * x
}

/// Which months a day lies between.
#[derive(Clone, Copy, Debug)]
pub struct Today {
    /// The month whose weather it is, the one it comes from or goes over into, and how far.
    now: i64,
    beside: i64,
    far: f32,
    /// By their middles, for what is usual.
    middles: (usize, usize, f32),
}

/// Days before and after the first of a month in which its weather comes in.
const TURNS: f64 = 4.0;

impl Today {
    pub fn of(day: Day) -> Today {
        let through = day.through_month();
        let count = day.month_count() as i64;
        let (from, to, far) = if through < 0.5 { (count - 1, count, through + 0.5) } else { (count, count + 1, through - 0.5) };
        let days = day.month().days() as f64;
        let near = |days: f64| (0.5 * (1.0 - days / TURNS)).max(0.0) as f32;
        let (beside, turn) = if through < 0.5 { (count - 1, near(through * days)) } else { (count + 1, near((1.0 - through) * days)) };
        Today { now: count, beside, far: turn, middles: (from.rem_euclid(12) as usize, to.rem_euclid(12) as usize, far as f32) }
    }
    /// Rain beside the usual, and degrees over the usual.
    #[inline]
    pub fn over(&self, skies: &Skies, p: &Place) -> (f32, f32) {
        let of = |m: i64| (skies.rain(p, m), skies.warmth(p, m) * p.strays[m.rem_euclid(12) as usize]);
        let (rain, warm) = of(self.now);
        if self.far <= 0.0 { return (rain, warm); }
        let (r, w) = of(self.beside);
        (rain + (r - rain) * self.far, warm + (w - warm) * self.far)
    }
    /// A figure given by months, as it is today.
    #[inline]
    pub fn of_month(&self, by_month: &[f32; 12]) -> f32 {
        let (a, b, t) = self.middles;
        by_month[a] + (by_month[b] - by_month[a]) * t
    }
}
