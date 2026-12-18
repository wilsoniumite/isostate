//! What each crop asks of a year, and how well a place's twelve months give it (goods.md, piece 5).
//!
//! The table is FAO's EcoCrop, row by row (`data/crop_climate.toml`, each number with its column and the
//! crop's EcoPort code). The reading is EcoCrop's own way, as Hijmans and others wrote it for DIVA-GIS
//! (2001): a crop stands in the field for a run of months as long as the mean of its quickest and its
//! slowest variety's seasons (GMIN and GMAX), the run is judged by its mean warmth against the crop's range
//! (EcoCrop's temperatures are the growing season's mean), the year by its rain, and the crop by the less
//! of the two; a place fits as well as its best run of months. A run with a month whose nights fall below
//! the crop's killing temperature fits nothing. One difference, with its reason:
//!
//! - DIVA-GIS judges each month of the run against the range and takes the worst. A crop's warmth is its
//!   season's heat, and a cool April is made up by a warm July: read month by month, England's wheat
//!   (April's mean 7.9 °C, near wheat's least) would fit poorly, where it gave 20.8 bushels an acre about
//!   1770 (Clark 2002, table 9). Read on the season's mean, England's six months from April fit wheat 0.81.
//!   Until 18 December 2026 the run was the quickest variety's alone, and maize and millet then ripened in
//!   two warm months anywhere, so that England grew maize.
//!
//! A month's nights are taken as 5 °C below its mean, half of a usual day's swing of 10 °C (the planet gives
//! only the mean): a choice, goods-choices.md, "Crops". The farmer sows the cereal that brings him most, its
//! fit times its price a bushel against wheat's (`price`, Clark's English prices of 1750 to 1769), each
//! yielding as many bushels as wheat where its year fits it as well (`value`).
//!
//! A flood plain's crop has the water the river brings: where the year is drier than the crop's best, the
//! share of the square the river floods is watered to it (the Nile's valley). A year too wet stays too wet.
//!
//! No `exp`, `powf` or `sin` here: the region is the same on every machine.

use serde::Deserialize;

/// One crop's needs (`data/crop_climate.toml`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crop {
    pub key: String,
    pub name: String,
    pub latin: String,
    pub ecoport: u32,
    /// The game's good the crop yields: every cereal yields grain.
    pub good: String,
    /// TMIN, TOPMN, TOPMX, TMAX: the growing season's mean temperature, °C.
    pub t: [f64; 4],
    /// RMIN, ROPMN, ROPMX, RMAX: the year's rain, mm.
    pub rain: [f64; 4],
    /// KTMP, the killing temperature, °C, where the database gives one.
    #[serde(default)]
    pub kill: Option<f64>,
    /// GMIN, GMAX: the growing season's length, days.
    pub days: [f64; 2],
    /// A cereal's price a bushel against wheat's (`data/crop_climate.toml`, the head), where it yields grain.
    #[serde(default)]
    pub price: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    crop: Vec<Crop>,
}

/// Every crop of the table, in its order.
pub fn crops() -> &'static [Crop] {
    static CROPS: std::sync::OnceLock<Vec<Crop>> = std::sync::OnceLock::new();
    CROPS.get_or_init(|| toml::from_str::<File>(include_str!("../data/crop_climate.toml")).expect("crop_climate.toml").crop)
}

/// A crop by its key.
pub fn crop(key: &str) -> Option<&'static Crop> {
    crops().iter().find(|c| c.key == key)
}

/// The keys of the crops that yield `good`.
pub fn yielding(good: &str) -> Vec<&'static str> {
    crops().iter().filter(|c| c.good == good).map(|c| c.key.as_str()).collect()
}

/// How far a month's nights fall below its mean, °C (the module's note).
pub const NIGHT_BELOW_MEAN_C: f64 = 5.0;

/// The mean length of a month, days.
const MONTH_DAYS: f64 = 30.44;

/// EcoCrop's trapezoid: 0 at or below `r[0]`, rising to 1 at `r[1]`, 1 to `r[2]`, falling to 0 at `r[3]`.
pub fn trapezoid(r: &[f64; 4], x: f64) -> f64 {
    if x <= r[0] || x >= r[3] {
        0.0
    } else if x < r[1] {
        (x - r[0]) / (r[1] - r[0])
    } else if x <= r[2] {
        1.0
    } else {
        (r[3] - x) / (r[3] - r[2])
    }
}

impl Crop {
    /// The months it stands in the field: the mean of its quickest and slowest varieties' seasons, GMIN and
    /// GMAX, in whole months (1 to 12), as DIVA-GIS reads them.
    pub fn months(&self) -> usize {
        let m = (0.5 * (self.days[0] + self.days[1]) / MONTH_DAYS).round();
        (m as usize).clamp(1, 12)
    }

    /// How well a year fits the crop, 0 to 1, and the month its best run begins (0 is January): the
    /// twelve months' mean temperature, °C, and rain, mm, January first, and the share of the place a
    /// river floods (0 to 1).
    pub fn fit_from(&self, temp_c: &[f32; 12], rain_mm: &[f32; 12], river: f64) -> (f64, usize) {
        let rain: f64 = rain_mm.iter().map(|&r| r as f64).sum();
        let mut water = trapezoid(&self.rain, rain);
        if rain < self.rain[1] {
            water += river.clamp(0.0, 1.0) * (1.0 - water);
        }
        let n = self.months();
        let mut best = (0.0, 0);
        for start in 0..12 {
            let mut sum = 0.0;
            let mut killed = false;
            for k in 0..n {
                let t = temp_c[(start + k) % 12] as f64;
                if self.kill.is_some_and(|kill| t - NIGHT_BELOW_MEAN_C < kill) {
                    killed = true;
                    break;
                }
                sum += t;
            }
            let warm = trapezoid(&self.t, sum / n as f64);
            let fit = if killed { 0.0 } else { warm.min(water) };
            if fit > best.0 {
                best = (fit, start);
            }
        }
        best
    }

    /// How well a year fits the crop, 0 to 1 (`fit_from`).
    pub fn fit(&self, temp_c: &[f32; 12], rain_mm: &[f32; 12], river: f64) -> f64 {
        self.fit_from(temp_c, rain_mm, river).0
    }

    /// What an acre of the crop brings against an acre of wheat where its year fits wheat fully: its fit
    /// times its price a bushel against wheat's (1 where the table gives none).
    pub fn value(&self, fit: f64) -> f64 {
        fit * self.price.unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Central England, 1961 to 1990, and 800 mm spread as England's falls (the core's `ISLAND_*`).
    const ENGLAND_T: [f32; 12] = [3.8, 3.8, 5.7, 7.9, 11.2, 14.2, 16.1, 15.8, 13.6, 10.6, 6.5, 4.7];
    const ENGLAND_R: [f32; 12] = [78.0, 57.0, 61.0, 55.0, 56.0, 58.0, 56.0, 70.0, 68.0, 78.0, 80.0, 83.0];

    #[test]
    fn every_crop_reads_and_its_ranges_rise() {
        assert!(crops().len() >= 11);
        for c in crops() {
            for r in [c.t, c.rain] {
                assert!(r[0] < r[1] && r[1] <= r[2] && r[2] < r[3], "{}: {r:?}", c.key);
            }
            assert!(c.days[0] <= c.days[1], "{}", c.key);
        }
        assert_eq!(yielding("mat_cotton"), vec!["cotton"]);
        assert!(yielding("grain").contains(&"wheat"));
    }

    #[test]
    fn england_grows_wheat_and_flax_and_no_cotton() {
        let f = |k: &str| crop(k).unwrap().fit(&ENGLAND_T, &ENGLAND_R, 0.0);
        assert!(f("wheat") > 0.7, "wheat {}", f("wheat"));
        assert!(f("flax") > 0.7, "flax {}", f("flax"));
        assert_eq!(f("cotton"), 0.0);
        assert!(f("maize") < 0.5 * f("wheat") && f("millet") < 0.5 * f("wheat"), "maize {} millet {}", f("maize"), f("millet"));
        assert_eq!(f("rice"), 0.0);
        // and wheat brings the most of the cereals, barley and rye next, as England sowed them
        let v = |k: &str| crop(k).unwrap().value(f(k));
        for k in ["barley", "oats", "rye", "maize", "rice", "sorghum", "millet"] {
            assert!(v("wheat") > v(k), "wheat {} against {k} {}", v("wheat"), v(k));
        }
    }

    #[test]
    fn a_hot_year_grows_rice_where_wet_and_cotton_where_drier_and_wheat_least() {
        let t = [24.0f32, 25.0, 27.0, 29.0, 30.0, 29.0, 28.0, 28.0, 28.0, 27.0, 25.0, 24.0];
        let wet = [20.0f32, 30.0, 40.0, 80.0, 200.0, 300.0, 300.0, 300.0, 250.0, 150.0, 30.0, 20.0];
        let drier = wet.map(|r| r * 0.55);
        let f = |k: &str, r: &[f32; 12]| crop(k).unwrap().fit(&t, r, 0.0);
        assert!(f("rice", &wet) > 0.9, "rice {}", f("rice", &wet));
        assert!(f("cotton", &drier) > 0.9 && f("rice", &drier) == 0.0, "cotton {}", f("cotton", &drier));
        for r in [&wet, &drier] {
            assert!(f("wheat", r) < f("maize", r), "wheat {} maize {}", f("wheat", r), f("maize", r));
        }
    }

    #[test]
    fn a_river_waters_a_dry_year_and_frost_kills() {
        let t = [14.0f32, 16.0, 19.0, 23.0, 27.0, 30.0, 31.0, 31.0, 28.0, 24.0, 19.0, 15.0];
        let r = [5.0f32; 12];
        let cotton = crop("cotton").unwrap();
        assert_eq!(cotton.fit(&t, &r, 0.0), 0.0);
        assert!(cotton.fit(&t, &r, 1.0) > 0.9);
        // the prairie (Saskatoon, about): wheat in the six months whose nights stay above freezing, and a
        // winter colder by two degrees in spring and autumn grows none
        let prairie = [-15.0f32, -12.0, -5.0, 5.0, 11.5, 16.0, 19.0, 18.0, 11.5, 5.0, -4.0, -12.0];
        let wheat = crop("wheat").unwrap();
        let (fit, start) = wheat.fit_from(&prairie, &ENGLAND_R, 0.0);
        assert!(fit > 0.5 && start == 3, "{fit} from {start}");
        let colder = prairie.map(|t| if (4.0..=6.0).contains(&t) { t - 2.0 } else { t });
        assert_eq!(wheat.fit(&colder, &ENGLAND_R, 0.0), 0.0);
    }
}
