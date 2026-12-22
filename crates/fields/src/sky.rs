//! The weather of each day (design page 4, "Weather from year to year").
//!
//! One part belongs to the year and the whole region, one to the year and the district, and
//! one to the month and the district. A district is a stretch of country about thirty
//! kilometres across. A tract mixes the skies of the two districts nearest to it, so no
//! line can be seen where one sky ends. Nothing here is remembered: whoever asks for the
//! sky of a day gets the same one again.
//!
//! How far rain strays from the usual depends on the climate. Where little falls, it falls
//! unevenly.

use crate::given::*;
use base::*;
use board::Look;

/// Today's sky over each district: how far rain and warmth stray from the usual, both with
/// a spread of about 1.
#[derive(Clone, Debug, Default)]
pub struct Sky {
    pub rain: Vec<f32>,
    pub warm: Vec<f32>,
    /// The months this day lies between, by their middles, and how far.
    pub months: (usize, usize, f32),
}

pub fn today(look: &Look, districts: usize) -> Sky {
    let day = look.day;
    let through = day.through_month();
    let count = day.month_count();
    let (from, to, far) = if through < 0.5 { (count - 1, count, through + 0.5) } else { (count, count + 1, through - 0.5) };

    // The year of the weather turns in late autumn, over two months and not in one night.
    let turned = maths::ease(290.0, 350.0, day.of_year() as f64);
    let year = day.year() as i64;
    let sky = look.chance.why("sky");
    let blend = |c: Chance, a: i64, b: i64, t: f64| maths::lerp(c.nth(a).bell(), c.nth(b).bell(), t);
    // Between two draws the spread is narrower than of either; this makes up for it.
    let even = |t: f64| 1.0 / maths::sqrt(t * t + (1.0 - t) * (1.0 - t));

    let (w_all, w_district) = (look.given(&SKY_SHARED), look.given(&SKY_DISTRICT));
    let w_month = maths::sqrt((1.0 - w_all * w_all - w_district * w_district).max(0.0));
    let of = |what: &str| -> Vec<f32> {
        let c = sky.why(what);
        let all = blend(c.why("region"), year, year + 1, turned) * even(turned);
        (0..districts)
            .map(|d| {
                let own = c.who(key_of("district").and(d as u64));
                let near = blend(own.why("year"), year, year + 1, turned) * even(turned);
                let month = blend(own.why("month"), from as i64, to as i64, far) * even(far);
                (w_all * all + w_district * near + w_month * month) as f32
            })
            .collect()
    };
    Sky { rain: of("rain"), warm: of("warmth"), months: (from.rem_euclid(12) as usize, to.rem_euclid(12) as usize, far as f32) }
}

impl Sky {
    /// What a tract under two districts has.
    #[inline]
    pub fn over(&self, under: [u16; 2], mix: f32) -> (f32, f32) {
        let of = |list: &[f32]| {
            let a = list.get(under[0] as usize).copied().unwrap_or(0.0);
            let b = list.get(under[1] as usize).copied().unwrap_or(0.0);
            a + (b - a) * mix
        };
        (of(&self.rain), of(&self.warm))
    }
    /// A figure given by months, as it is today.
    #[inline]
    pub fn of_month(&self, by_month: &[f32; 12]) -> f32 {
        let (a, b, t) = self.months;
        by_month[a] + (by_month[b] - by_month[a]) * t
    }
}
