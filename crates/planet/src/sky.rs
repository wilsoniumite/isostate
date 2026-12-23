//! The sky: how warm each place is in each month, and how much rain falls there (design
//! page 4).
//!
//! Warmth comes from latitude, height and the sea. Rain comes with the wind: air takes up
//! water over the sea, drops it where the belts of the sky lift it or where it has to
//! climb, and arrives dry behind a range or far inland. Nothing here knows a desert or a
//! jungle; they are what is left when the air has gone by.
//!
//! **Only the sky is squeezed.** The belts keep the latitudes they have on the Earth, so
//! on a ball an eighteenth as large the air has an eighteenth of the way to go between
//! them. Every distance the air travels is therefore reckoned as so many times longer
//! than it is on the ground ([`Squeeze`]). Heights are true: a range takes as much water
//! out of the air as it would on the Earth.

mod sun;
pub(crate) mod wind;

use crate::Net;
use crate::work::Work;
use base::maths;
use rayon::prelude::*;
use std::sync::Arc;
pub(crate) use sun::by_pole;
use sun::Sun;
use wind::{Air, belt_wind, lift};

/// The Earth's radius, against which the belts of a smaller ball are squeezed.
const EARTH_KM: f64 = 6371.0;
/// Seconds in a month, over a thousand metres in a kilometre: turns millimetres dropped
/// for each kilometre, in air of so many metres a second, into millimetres a month.
const KM_TO_MONTH: f64 = 2630.0;

base::givens! { pub(crate) GIVENS:
    /// Degrees added all over the planet when the setting of warmth is doubled, and taken
    /// away when it is turned to nought.
    WARMTH_SPANS_C = 20.0, "°C", Chosen, "a planet of snow at one end, a hot desert at the other";
    /// Half the difference between summer and winter in the heart of a large land, at a
    /// latitude whose sine is one.
    LAND_SWINGS_C = 25.0, "°C", Unchecked, "Kiev, Irkutsk, Yakutsk";
    /// The same over the sea.
    SEA_SWINGS_C = 8.0, "°C", Unchecked, "Valentia, Bermuda, Tórshavn";
    /// Every kilometre of height takes off so much warmth.
    LAPSE_C_KM = 6.5, "°C a km", Read, "design page 4";
    /// Water the air can hold over a warm sea, from the ground to the top of the sky.
    HOLDS_MM = 55.0, "mm at 27 °C", Unchecked, "precipitable water of the tropics";
    /// How much more water air can hold for each degree.
    HOLDS_MORE = 0.065, "a degree", Unchecked, "Clausius and Clapeyron";
    /// Half to two thirds of the water in the air lies below this height.
    THIN_M = 2300.0, "m", Unchecked, "scale height of water in the air";
    /// How far air travels under ordinary storms before its water has fallen out. Water
    /// stays nine days in the air at seven metres a second, over the whole ball; the belts
    /// lift three quarters as much as those storms on the mean.
    WATER_LASTS_KM = 4000.0, "km of sky", WorkedOut, "residence time of water in the air, Trenberth 1998";
    /// How far dry air travels over the sea before it is moist again: a warm sea gives off
    /// four to five millimetres a day.
    SEA_FILLS_KM = 700.0, "km of sky", WorkedOut, "evaporation of the oceans by latitude";
    /// Share of the rain on warm land that rises again and falls further on.
    RISES_AGAIN = 0.62, "share", Unchecked, "evaporation beside rain over all land, Trenberth and others 2007";
    /// How much of what falls is missed further inland. With all of it, every land on so
    /// small a ball would be as dry at its heart as the middle of Asia.
    DRIES = 0.5, "share", Chosen, "between the Earth's sky and one squeezed as far as the belts";
    /// Share of the water carried up a slope that falls there.
    CLIMB_DROPS = 0.6, "share", Unchecked, "drying ratios of ranges, Smith 2006";
    /// How far inland the sea keeps a climate mild, along the wind.
    MILD_KM = 1500.0, "km of sky", Unchecked, "yearly swing of warmth from Ireland to Russia";
    /// The cold water that wells up along the west coasts of dry latitudes.
    COLD_CURRENT_C = -6.0, "°C", Unchecked, "Peru, Namibia, California beside their latitudes";
    /// The warm drift along west coasts nearer the poles, and the cold one opposite.
    WARM_DRIFT_C = 5.0, "°C", Unchecked, "Norway and Labrador beside their latitudes";
}

/// How much further the air has gone than the ground below it.
#[derive(Clone, Copy)]
struct Squeeze {
    /// Kilometres of sky for one of ground.
    sky: f64,
    /// How much of what falls is missed further inland, with the player's setting in it.
    /// At nought every coast is mild and no land is dry at the heart.
    dries: f64,
}

/// Works out warmth and rain for every month at every point.
pub(crate) fn weather(work: &mut Work) {
    let net = Arc::clone(&work.net);
    let n = net.len();
    if n == 0 {
        work.warmth = Vec::new();
        work.rain = Vec::new();
        return;
    }
    let set = work.settings.clone();
    let squeeze = Squeeze { sky: EARTH_KM / set.radius_km, dries: set.sky_squeeze * DRIES.value };
    let sun = Sun::of(set.axial_tilt, set.warmth);
    let air = Air::over(&net, set.radius_km);
    let sea: Vec<bool> = work.height.par_iter().map(|h| *h < work.sea_m).collect();

    // Air feels a range and not each of its rocks: heights are smoothed over a few
    // kilometres, and so is the edge of the sea, which is how far a sea breeze reaches.
    let step = net.spacing_km(set.radius_km);
    let passes = ((3.0 / step) * (3.0 / step) / 0.3).clamp(2.0, 40.0) as usize;
    let above: Vec<f32> = work.height.par_iter().map(|h| (h - work.sea_m).max(0.0) as f32).collect();
    let high = smooth(&net, above, passes);
    let breeze = smooth(&net, sea.par_iter().map(|s| if *s { 1.0 } else { 0.0 }).collect(), passes);

    let current = currents(&air, &sea, squeeze);
    let near_current = smooth(&net, current.clone(), passes);
    let (mild, drift) = reach_of_the_sea(&air, &sea, &breeze, &current, &near_current, squeeze);

    let warmth: Vec<[f32; 12]> = (0..n)
        .into_par_iter()
        .map(|p| {
            let lat = air.lat[p] as f64;
            let height = (work.height[p] - work.sea_m).max(0.0);
            let year = sun.year(lat) + drift[p] as f64 - LAPSE_C_KM.value * height / 1000.0;
            std::array::from_fn(|m| (year + sun.swing(lat, mild[p] as f64, m)) as f32)
        })
        .collect();

    let months: Vec<Vec<f32>> = (0..12usize)
        .into_par_iter()
        .map(|m| {
            let month = MonthOf { air: &air, sun: &sun, squeeze, sea: &sea, high: &high, mild: &mild, drift: &drift, warmth: &warmth, m };
            smooth(&net, month.rain(), 2)
        })
        .collect();
    work.rain = (0..n)
        .into_par_iter()
        .map(|p| std::array::from_fn(|m| (months[m][p] as f64 * set.rain).max(0.0) as f32))
        .collect();
    work.warmth = warmth;
}

/// Each point takes on some of what its neighbours have, over and over. Spreads a thing
/// evenly to all sides by about half the spacing times the root of the passes.
pub(crate) fn smooth(net: &Net, mut of: Vec<f32>, passes: usize) -> Vec<f32> {
    for _ in 0..passes {
        of = (0..of.len())
            .into_par_iter()
            .map(|p| {
                let around = net.around(p);
                if around.is_empty() {
                    return of[p];
                }
                let sum: f64 = around.iter().map(|o| of[*o as usize] as f64).sum();
                (0.4 * of[p] as f64 + 0.6 * sum / around.len() as f64) as f32
            })
            .collect();
    }
    of
}

/// A hill round a middle, for things that belong to a belt.
fn hill(x: f64, middle: f64, wide: f64) -> f64 {
    let t = (x - middle) / wide;
    maths::exp(-t * t)
}

/// How much warmer or colder than its latitude the sea is. Water turns with the wind in
/// great rings. It comes from the pole down the west coasts of the dry latitudes, where
/// cold water also wells up from below, and from the equator along the east coasts;
/// nearer the poles it is the other way about. That is why one shore of a continent has a
/// desert beside the sea where the other has woods.
fn currents(air: &Air, sea: &[bool], squeeze: Squeeze) -> Vec<f32> {
    // Two walks: from each shore outward to the west of it, and to the east of it.
    let reach = |eastward: bool| {
        let mut near = vec![0f32; sea.len()];
        let to = if eastward { 1.0 } else { -1.0 };
        // Twice round, so that an ocean lying across longitude 180 is one ocean.
        air.blow(
            2,
            |_| [to, 0.0],
            |p, up, far, _| {
                near[p] = if sea[p] {
                    let came: f64 = up.iter().map(|(o, share)| near[*o] as f64 * share).sum();
                    (came * maths::exp(-far * squeeze.sky / 900.0)) as f32
                } else {
                    1.0
                };
            },
        );
        near
    };
    let (west_of_land, east_of_land) = rayon::join(|| reach(false), || reach(true));
    (0..sea.len())
        .into_par_iter()
        .map(|p| {
            if !sea[p] {
                return 0.0;
            }
            let lat = (air.lat[p] as f64).abs();
            let (dry, cool) = (hill(lat, 23.0, 11.0), hill(lat, 58.0, 11.0));
            let west = west_of_land[p] as f64 * (dry * COLD_CURRENT_C.value + cool * WARM_DRIFT_C.value);
            let east = east_of_land[p] as f64 * (dry * 0.3 - cool) * WARM_DRIFT_C.value;
            (west + east) as f32
        })
        .collect()
}

/// How much of the sea is still in the air at each point: 1 over the sea, falling inland
/// along the wind; and how much of the sea's own warmth or cold it brings.
fn reach_of_the_sea(air: &Air, sea: &[bool], breeze: &[f32], current: &[f32], near_current: &[f32], squeeze: Squeeze) -> (Vec<f32>, Vec<f32>) {
    let mut mild: Vec<f32> = breeze.to_vec();
    let mut drift: Vec<f32> = near_current.to_vec();
    air.blow(
        2,
        |p| belt_wind(air.lat[p] as f64),
        |p, up, far, _| {
            if sea[p] {
                mild[p] = 1.0;
                drift[p] = current[p];
                return;
            }
            let left = maths::exp(-far * squeeze.sky * squeeze.dries / DRIES.value / MILD_KM.value);
            let (mut m, mut d) = (0.0f64, 0.0f64);
            for (o, share) in up {
                m += mild[*o] as f64 * share;
                d += drift[*o] as f64 * share;
            }
            mild[p] = (m * left).max(breeze[p] as f64) as f32;
            let (carried, beside) = (d * left, near_current[p] as f64);
            drift[p] = (if carried.abs() > beside.abs() { carried } else { beside }) as f32;
        },
    );
    (mild, drift)
}

/// All that goes into one month's rain.
struct MonthOf<'a> {
    air: &'a Air<'a>,
    sun: &'a Sun,
    squeeze: Squeeze,
    sea: &'a [bool],
    high: &'a [f32],
    mild: &'a [f32],
    drift: &'a [f32],
    warmth: &'a [[f32; 12]],
    m: usize,
}

impl MonthOf<'_> {
    /// Millimetres in the month. The air is followed along the wind, twice round the ball
    /// so that what leaves on one side comes in on the other.
    fn rain(&self) -> Vec<f32> {
        let n = self.sea.len();
        let m = self.m;
        let follows = self.sun.follows(m);
        // What the air over a point can hold. The warmth is brought down to the sea, since
        // the thinning with height is reckoned by itself; and the sky above feels half of
        // the ground's swing between summer and winter.
        let holds: Vec<f32> = (0..n)
            .map(|p| {
                let high = self.high[p] as f64;
                let swing = self.sun.swing(self.air.lat[p] as f64, self.mild[p] as f64, m);
                let warm = self.warmth[p][m] as f64 - swing * 0.5 + LAPSE_C_KM.value * high / 1000.0;
                (HOLDS_MM.value * maths::exp(HOLDS_MORE.value * (warm - 27.0).min(18.0)) * maths::exp(-high / THIN_M.value)) as f32
            })
            .collect();
        let mut water: Vec<f32> = holds.iter().map(|h| h * 0.7).collect();
        let mut fell = vec![0f32; n];
        self.air.blow(
            2,
            |p| belt_wind(self.air.lat[p] as f64 - follows * 0.5),
            |p, up, far, speed| {
                let (mut came, mut from_high) = (0.0f64, 0.0f64);
                for (o, share) in up {
                    came += water[*o] as f64 * share;
                    from_high += self.high[*o] as f64 * share;
                }
                let sky_km = far * self.squeeze.sky;
                let hold = holds[p] as f64;
                let moist = came / hold.max(1e-3);
                let lifted = came * self.lifted(p, follows) * ((moist - 0.15) / 0.55).clamp(0.0, 1.4) * sky_km / WATER_LASTS_KM.value;
                let climbs = (self.high[p] as f64 - from_high).max(0.0);
                let climbed = came * CLIMB_DROPS.value * (1.0 - maths::exp(-climbs / THIN_M.value)) * (moist / 0.8).min(1.0);
                let mut drops = lifted + climbed;
                drops += (came - drops - hold).max(0.0);
                // Air never gives up all it has within one step.
                let drops = drops.min(came * 0.9);
                // Where the winds are light the air is fed from both sides, and as much of it
                // comes by as elsewhere.
                fell[p] = (drops / sky_km.max(1e-6) * speed.max(6.0) * KM_TO_MONTH) as f32;

                let mut left: f64;
                if self.sea[p] {
                    left = came - drops;
                    let full = 0.8 * hold;
                    left += (full - left).max(0.0) * (1.0 - maths::exp(-sky_km / SEA_FILLS_KM.value));
                } else {
                    // Some of it rises again from warm ground. The rest is gone, and above a
                    // setting of 2 more than that, as if the way were longer.
                    let again = RISES_AGAIN.value * maths::ease(-5.0, 10.0, self.warmth[p][m] as f64);
                    left = came - drops * (1.0 - again) * self.squeeze.dries;
                }
                water[p] = left.max(0.0) as f32;
            },
        );
        fell
    }

    /// How readily the sky lifts the air here this month, beside ordinary weather.
    fn lifted(&self, p: usize, follows: f64) -> f64 {
        let lat = self.air.lat[p] as f64;
        let inland = 1.0 - self.mild[p] as f64;
        // The belts follow the sun. The meeting of the trades goes further over land, which
        // warms faster than the sea; that is the monsoon, rain in the summer half where the
        // sea lies towards the equator. The storms of the west winds move less.
        let meeting = lat - follows * maths::lerp(0.4, 0.55, inland);
        let storms = lat - follows * 0.25;
        // Winter storms are stronger, and in summer the warm ground throws up showers,
        // except where the sky sinks.
        let swing = self.sun.swing(lat, self.mild[p] as f64, self.m);
        let winter = if swing < 0.0 { 1.25 } else { 1.0 };
        let showers = inland * (swing / 15.0).clamp(0.0, 1.0) * 0.6 * maths::ease(28.0, 42.0, storms.abs());
        // Air that lies on cold water does not rise.
        let still = (1.0 + self.drift[p] as f64 / 8.0).clamp(0.25, 1.3);
        (lift(meeting, storms, winter) + showers) * still
    }
}

/// The strength of the wind over the sea, all twelve months together.
pub(crate) fn usual_wind(lat: f64) -> f64 {
    let each = (0..12).map(|m| {
        // They swing some way behind the sun, as in the months of rain.
        let follows = 0.5 * 23.4 * maths::sin(maths::PI * 2.0 * (m as f64 - 3.0) / 12.0);
        let [along, up] = belt_wind(lat - follows);
        maths::sqrt(along * along + up * up)
    });
    each.sum::<f64>() / 12.0
}
