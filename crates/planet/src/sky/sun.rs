//! What the sun gives each latitude, by the year and by the month.

use super::{LAND_SWINGS_C, SEA_SWINGS_C, WARMTH_SPANS_C};
use base::maths;

/// Degrees of latitude and the mean warmth of the year at sea level (design page 4).
const TABLE: [(f64, f64); 5] = [(0.0, 27.0), (30.0, 20.0), (50.0, 8.0), (60.0, 0.0), (90.0, -17.0)];
/// How steeply the curve through the table runs at each of its points: the harmonic mean
/// of the slopes on both sides, which keeps a curve from overshooting (Fritsch and
/// Carlson 1980), and level at the equator and the pole, where the ball is round.
const SLOPES: [f64; 5] = [0.0, -0.336, -0.686, -0.663, 0.0];
const EARTH_TILT: f64 = 23.4;

pub(crate) struct Sun {
    /// Mean warmth of the whole ball, by the table.
    mean: f64,
    /// How strongly warmth falls from the equator to the poles, beside the Earth. Below
    /// nought when the axis lies so far over that the poles get more sun in a year.
    falls: f64,
    /// How strong the seasons are beside the Earth.
    seasons: f64,
    /// Degrees north that the sun stands at midsummer.
    tilt: f64,
    shift: f64,
}

impl Sun {
    /// `tilt` is beside the Earth's at 1.
    pub fn of(tilt: f64, warmth: f64) -> Sun {
        let tilt = (tilt * EARTH_TILT).clamp(0.0, 90.0);
        // The yearly sun at a latitude, as far as it differs from the mean of the ball,
        // goes with this number (North 1975): 0.763 for the Earth, nought at a tilt of
        // 55 degrees, -0.5 for a planet lying on its side.
        let gathers = |tilt: f64| {
            let c = maths::cos(tilt.to_radians());
            (3.0 * c * c - 1.0) / 2.0
        };
        // Each belt of latitude counts by its share of the ball.
        let (mut sum, mut all) = (0.0, 0.0);
        for d in 0..90 {
            let lat = d as f64 + 0.5;
            let wide = maths::cos(lat.to_radians());
            sum += by_table(lat) * wide;
            all += wide;
        }
        Sun {
            mean: sum / all,
            falls: gathers(tilt) / gathers(EARTH_TILT),
            seasons: maths::sin(tilt.to_radians()) / maths::sin(EARTH_TILT.to_radians()),
            tilt,
            shift: (warmth - 1.0) * WARMTH_SPANS_C.value,
        }
    }

    /// Mean warmth of the year at sea level, far from any current. A warmer or colder
    /// planet changes most near its poles.
    pub fn year(&self, lat: f64) -> f64 {
        self.mean + (by_table(lat.abs()) - self.mean) * self.falls + self.shift * by_pole(lat)
    }

    /// Degrees above or below the year's mean in a month (0 is January). The sea is
    /// warmest a month later than the land.
    pub fn swing(&self, lat: f64, mild: f64, month: usize) -> f64 {
        let high = maths::sin(lat.abs().to_radians());
        let half = maths::lerp(LAND_SWINGS_C.value, SEA_SWINGS_C.value, mild) * high + 0.5;
        let warmest = maths::lerp(6.1, 7.1, mild) + if lat < 0.0 { 6.0 } else { 0.0 };
        half * self.seasons * maths::cos(maths::TAU / 12.0 * (month as f64 - warmest))
    }

    /// Where the sun stands, in degrees north, a month ago: the sky needs that long.
    pub fn follows(&self, month: usize) -> f64 {
        self.tilt * maths::cos(maths::TAU / 12.0 * (month as f64 - 6.2))
    }
}

/// A change of the planet's warmth by one degree changes a latitude by this much: less at
/// the equator, twice as much at the poles, one over the whole ball.
pub(crate) fn by_pole(lat: f64) -> f64 {
    let s = maths::sin(lat.to_radians());
    0.7 + 0.9 * s * s
}

fn by_table(lat: f64) -> f64 {
    let lat = lat.clamp(0.0, 90.0);
    let i = (0..4usize).find(|&i| lat <= TABLE[i + 1].0).unwrap_or(3);
    let ((x0, y0), (x1, y1)) = (TABLE[i], TABLE[i + 1]);
    let wide = x1 - x0;
    let t = (lat - x0) / wide;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * wide * SLOPES[i]
        + (3.0 * t2 - 2.0 * t3) * y1
        + (t3 - t2) * wide * SLOPES[i + 1]
}
