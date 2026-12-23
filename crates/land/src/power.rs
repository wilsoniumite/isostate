//! What the sky over a place gives to somebody who would make power of it: hours of full sun and
//! of full wind in a year.

use crate::Land;
use crate::given::*;
use base::*;

const HOURS_IN_YEAR: f64 = calendar::DAYS_IN_YEAR as f64 * 24.0;

impl Land {
    /// Metres a second at the hub of a tall turbine, on the mean of the year.
    pub fn wind_ms(&self, at: TractId, givens: &Givens) -> f64 {
        let Some(t) = self.tracts.get(at) else { return 0.0 };
        let shore = |id: TractId| self.tracts.get(id).is_some_and(|t| t.by_sea);
        // The first few kilometres behind the shore have half of what the shore has more.
        let near = if t.by_sea { 1.0 } else if t.beside.iter().any(|b| shore(b.tract)) { 0.5 } else { 0.0 };
        let (by_sea, inland) = (givens.get(&WIND_BY_SEA), givens.get(&WIND_INLAND));
        let left = inland + (by_sea - inland) * near + givens.get(&WIND_ON_HEIGHTS) * t.height_m.max(0.0) as f64 / 100.0;
        planet::wind_ms(self.region.middle.lat as f64) * left
    }

    /// Hours in a year for which the wind there would drive a turbine at full strength. It gives
    /// little under four metres a second, and more than half of the year is out of reach.
    pub fn wind_hours(&self, at: TractId, givens: &Givens) -> f64 {
        // From memory (Masters, Renewable and Efficient Electric Power Systems): the share of full
        // strength is 0.087 of the mean wind less the generator's kilowatts by the square of the
        // blades' reach, 0.25 for machines of 2000 and since.
        (0.087 * self.wind_ms(at, givens) - 0.25).clamp(0.0, 0.6) * HOURS_IN_YEAR
    }

    /// Hours in a year of full sun on panels there, by how far from the equator it is and how much
    /// more rain falls than the warmth can dry.
    pub fn sun_hours(&self, at: TractId, givens: &Givens) -> f64 {
        let Some(t) = self.tracts.get(at) else { return 0.0 };
        // Megajoules on a level square metre over the clouds in a day; the mean of the year goes
        // with the height of the sun.
        let over = 36.0 * maths::cos((self.region.middle.lat as f64).to_radians()).max(0.2);
        let rain: f64 = t.rain_mm.iter().map(|r| *r as f64).sum();
        // Holdridge: 59 mm a year dry off for each degree of the year's warmth, frost left out.
        let dries = 58.9 * t.warmth_c.iter().map(|c| (*c as f64).clamp(0.0, 30.0)).sum::<f64>() / 12.0;
        let wet = rain / dries.max(50.0);
        let clear = givens.get(&CLEAR_SKY) - givens.get(&CLOUDS_TAKE) * wet / (wet + 0.5);
        over * clear * calendar::DAYS_IN_YEAR as f64 / 3.6 * givens.get(&PANELS_KEEP)
    }
}
