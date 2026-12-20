//! The region's own year, for the seasons' look (the hemisphere piece, 20 December 2026).
//!
//! Every look that goes by the season was drawn for the island's year, England's at 52.5° N
//! (`isostate_core::globeland::ISLAND_TEMP_C`): bare trees, frost and snow on the roofs about
//! midwinter, the wheat gold in July and the stubble ploughed in October, a low sun in January.
//! The clock's date is the phase of the calendar's year (0 the year's turn); the island's looks
//! read a phase of the island's year (0 its midwinter). Until this piece the one was the other, so
//! a region south of the equator had snow on its roofs in its January, its summer. Here the date
//! becomes the island's phase the region's own months say, three ways, each read from them:
//!
//! - **What grows** (`isle`): the fields' crops, the grass, the hedges, the woods' floor, the
//!   heath and the gardens. The region's year is moved round the calendar until
//!   its year of growing lines up with the island's, the two lined up by their first harmonics.
//!   Each month grows as far as it is warm enough and has the water to grow in, as the ground's
//!   shader greens the ground from a place's conditions (`living::warm_enough`,
//!   `Place::water_year`), and the faster the warmer it is (`drive`). So a temperate region south
//!   of the equator is half a year from the island, and one whose winter is mild and whose wet
//!   swings has its wet season for its summer and its dry season for its rest: the wet and dry
//!   seasons of the tropics.
//!   A whole shift, with no stretch, so that the island's own months give the island's own look to
//!   the day.
//! - **The broadleaves** (`leaves`): by Lexi's reading of the region's months
//!   (`Place::leafing`, `Leafing::island_phase`), as her living land's trees go by each place's
//!   own and the showcase's do: out, turning, gold and bare when its cold or its dry season says,
//!   and in leaf the year round where neither falls far enough. Where her reading has no
//!   broadleaves that shed at all (too dry for them, or too cold), the woods that stand there are
//!   of the kinds that keep their leaves (holm oak, eucalyptus and olive in the dry, the conifers
//!   in the cold), and are in leaf the year round too.
//! - **The cold** (`cold`, `snow_and_frost`): the snow on the roofs and the frost round the
//!   houses, the frost on the ground and the snow line come down the hills, the frozen pools,
//!   the rivers' steel and the smoke's fullness. The island's winter, moved round to the region's
//!   cold by its months' warmth alone (their first harmonic against the island's), and as deep as
//!   the region's coldest month is cold (`depth`): the island's whole winter at England's coldest
//!   month or colder, and none where the coldest month's nights stay above freezing.
//! - **The sun** (`sun_summer`): how high it stands at noon at the region's latitude on the date,
//!   on a planet of the region's tilt, read on the island's scale of its noon from midwinter to
//!   midsummer. The way it stands from (`look.toml` `sun.turn`, the south-west) is the look's, as
//!   the hedges' painted shadows are, and does not change south of the equator.
//!
//! A game on a planet has its region's months in the core's land (`Landform::climate`, each cell's,
//! the planet's at the cell's mean ground); the region's year is read from the cells people live
//! on, the land below the mountains inside the frontier, as the towns and the fields know it. A
//! recorded run, the showcase and the lab have none, and keep the island's own year, as they were.
//!
//! The season a player holds (the help card's slider, `--season`, a script's `season:`) is a season
//! of the region's own year, 0 its midwinter and 0.5 its midsummer, so that held summer is summer
//! on either side of the equator: it is turned into the date it falls on (`date_of`) where it is
//! held, and named from it (`season_of`). Lexi's living land reads each place's own months at the
//! date, turned into her phase of the year from midwinter (`living::phase_of`; `Leafing::island_phase`,
//! the ground's conditions), and what is here reads the island's looks only.

use crate::living::{smoothstep, warm_enough, Biome, Leafing, Place};
use isostate_core::globeland::{EARTH_TILT_DEG, ISLAND_LAT_DEG, ISLAND_RAIN_MM, ISLAND_TEMP_C};

/// The coldest month's mean (°C) at which a region's winter is the island's whole winter: England's
/// own coldest (Central England, 1961 to 1990, `ISLAND_TEMP_C`), whose look the island's is.
pub const WHOLE_WINTER_C: f32 = 3.8;

/// The coldest month's mean (°C) from which a region has no winter's cold to show: its nights, a
/// month's mean less 5 °C (`isostate_matter::crop_climate::NIGHT_BELOW_MEAN_C`, half a usual day's
/// swing), stay 5 °C above freezing, as far again as that. Lexi's broadleaves stop shedding by the
/// cold about there too (`living::Leafing::MILD`, 8 to 12 °C).
pub const NO_WINTER_C: f32 = 10.0;

/// How the broadleaves go through the region's year (Lexi's `Place::leafing`, as a place's own
/// trees go in the showcase and on her living land).
#[derive(Clone, Copy, PartialEq)]
enum Leaves {
    /// with the rest of what grows (`isle`): the island's own, where there are no months
    WithGrowth,
    /// by the region's months, as Lexi reads a place's
    Own(Leafing),
    /// in leaf the year round: the cold and the dry season never fall as far as their turning, or
    /// the year has no broadleaves that shed (the module's note)
    Evergreen,
}

impl std::fmt::Debug for Leaves {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Leaves::WithGrowth => "WithGrowth",
            Leaves::Own(_) => "Own",
            Leaves::Evergreen => "Evergreen",
        })
    }
}

/// The region's year, as the seasons' looks read it (the module's note).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionYear {
    /// how far the island's year of growing things is ahead of the date
    growth: f32,
    leaves: Leaves,
    /// how far the island's year of the cold is ahead of the date
    cold_shift: f32,
    /// how deep its winter's cold is against the island's, 0 to 1
    depth: f32,
    /// its latitude, degrees north, and its planet's tilt, degrees
    latitude: f32,
    tilt: f32,
}

/// The year of a run's region: its land's (`newland::NewLand::year`), or the island's where it has
/// none.
pub fn of(r: &crate::replay::Replay) -> RegionYear {
    r.land.as_ref().and_then(|l| l.year).unwrap_or_default()
}

impl Default for RegionYear {
    fn default() -> Self {
        RegionYear::island()
    }
}

/// The phase of the year (0 the year's turn) at which the first harmonic of twelve months' values,
/// January first, each at its month's middle, is highest; and how far it swings either side.
fn peak(v: &[f32; 12]) -> (f32, f32) {
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (m, &x) in v.iter().enumerate() {
        let a = std::f64::consts::TAU * (m as f64 + 0.5) / 12.0;
        c += x as f64 * a.cos();
        s += x as f64 * a.sin();
    }
    ((s.atan2(c) / std::f64::consts::TAU).rem_euclid(1.0) as f32, (2.0 * c.hypot(s) / 12.0) as f32)
}

/// The place a region's months make, for Lexi's readings of them (`living::Place`): nothing else
/// of it is asked.
fn place_of(latitude: f32, temperature: [f32; 12], rain: [f32; 12]) -> Place {
    Place {
        name: "the region".into(),
        biome: Biome::TemperateForest,
        latitude,
        temperature,
        rain,
        height: 0.0,
        base: 0.0,
        rock: crate::living::STONE.into(),
        realm: None,
        region: None,
        tides: false,
        inland: false,
        rises: None,
        hardpan: None,
        shaded: None,
        pan: 0.0,
        steppe: 0.0,
        spread: None,
    }
}

/// How fast things grow in each month, against the other months: as far as it is warm enough to
/// grow in and has the water to grow in (Lexi's readings, as the ground's shader greens a place's
/// open ground from them: `living::warm_enough`, `Place::water_year`), and the faster the warmer
/// (`Q10`). Where the winter is cold the warmth leads; where it is mild and the wet swings, the
/// wet; where neither swings far, the warm season still grows the faster.
fn drive(place: &Place) -> [f32; 12] {
    let water = place.water_year();
    std::array::from_fn(|m| {
        let t = place.temperature[m];
        warm_enough(t) * Q10.powf(t / 10.0) * water[m]
    })
}

/// How many times faster things grow for being 10 °C warmer: the usual doubling of a living
/// thing's rates for 10 °C (van 't Hoff's temperature coefficient, about 2 for most of them).
const Q10: f32 = 2.0;

/// The noon sun's height at a latitude on a planet of a tilt, at a phase of the year (0 midwinter in
/// the north), degrees: 90 less how far the latitude is from the sun's (its declination).
fn noon(latitude: f32, tilt: f32, phase: f32) -> f32 {
    let declination = -tilt * (phase * std::f32::consts::TAU).cos();
    90.0 - (latitude - declination).abs()
}

impl RegionYear {
    /// The island's own year: every look as it was drawn.
    pub fn island() -> RegionYear {
        RegionYear { growth: 0.0, leaves: Leaves::WithGrowth, cold_shift: 0.0, depth: 1.0, latitude: ISLAND_LAT_DEG, tilt: EARTH_TILT_DEG as f32 }
    }

    /// A region's year from its months: its latitude (degrees north), its planet's tilt (degrees),
    /// each month's mean temperature (°C) and rain (mm), January first.
    pub fn of(latitude: f32, tilt: f32, temperature: [f32; 12], rain: [f32; 12]) -> RegionYear {
        let island = place_of(ISLAND_LAT_DEG, ISLAND_TEMP_C, ISLAND_RAIN_MM);
        let place = place_of(latitude, temperature, rain);
        let shift = |a: f32, b: f32| (a - b + 0.5).rem_euclid(1.0) - 0.5;
        // the cold goes by the warmth alone; a year whose warmth does not swing (a planet with no
        // tilt; a thousandth of a degree is the sums' own noise) has no cold to time, and is timed
        // by its side of the equator
        let (warm, swing) = peak(&temperature);
        let cold_shift = if swing > 1e-3 { shift(peak(&ISLAND_TEMP_C).0, warm) } else if latitude < 0.0 { 0.5 } else { 0.0 };
        // and what grows by its growing, where it swings: a desert's, nothing in any month, has no
        // season to time, and goes by the cold
        let (grows, growing_swing) = peak(&drive(&place));
        let growth = if growing_swing > 1e-3 { shift(peak(&drive(&island)).0, grows) } else { cold_shift };
        let coldest = temperature.iter().cloned().fold(f32::MAX, f32::min);
        let leaves = place.leafing().map_or(Leaves::Evergreen, Leaves::Own);
        RegionYear { growth, leaves, cold_shift, depth: smoothstep(NO_WINTER_C, WHOLE_WINTER_C, coldest), latitude, tilt }
    }

    /// A game's region's year, from the core's land: the months of the cells people live on (dry,
    /// below the mountains, inside the frontier), each month's mean over them, and their mean
    /// latitude; none where the land has no months (the old island) or no such cell.
    pub fn of_land(lf: &isostate_core::landcells::Landform, terrain: &[u8], tilt: f32) -> Option<RegionYear> {
        use isostate_core::world::{HILLS, LOWLAND};
        let m = lf.climate.as_deref()?;
        let lived: Vec<usize> = (0..terrain.len().min(m.temp_c.len())).filter(|&c| matches!(terrain[c], LOWLAND | HILLS) && !lf.is_wild(c)).collect();
        if lived.is_empty() {
            return None;
        }
        let n = lived.len() as f64;
        let mean = |of: &Vec<[f32; 12]>| -> [f32; 12] { std::array::from_fn(|k| (lived.iter().map(|&c| of[c][k] as f64).sum::<f64>() / n) as f32) };
        let latitude = (lived.iter().map(|&c| m.lat_deg.get(c).copied().unwrap_or(0.0) as f64).sum::<f64>() / n) as f32;
        Some(RegionYear::of(latitude, tilt, mean(&m.temp_c), mean(&m.rain_mm)))
    }

    /// The phase of the island's year whose look of growing things the region has at a date (0 the
    /// year's turn): the fields, the grass, the hedges, the woods' floor, the heath and the gardens.
    pub fn isle(&self, date: f32) -> f32 {
        (date + self.growth).rem_euclid(1.0)
    }

    /// The phase of the island's year whose broadleaves the region's have at a date: as Lexi's
    /// reading of its months has them, or in summer's green the year round, or with the rest of
    /// what grows (`Leaves`).
    pub fn leaves(&self, date: f32) -> f32 {
        match self.leaves {
            Leaves::WithGrowth => self.isle(date),
            Leaves::Own(l) => l.island_phase(crate::living::phase_of(date)),
            Leaves::Evergreen => crate::living::Leafing::SUMMER,
        }
    }

    /// The phase of the island's year whose cold the region has at a date: its season, as a player
    /// names it (0 its midwinter, 0.5 its midsummer).
    pub fn season_of(&self, date: f32) -> f32 {
        (date + self.cold_shift).rem_euclid(1.0)
    }

    /// The date (0 the year's turn) on which the region is in a season of its own year (0 its
    /// midwinter, 0.5 its midsummer): what a season held is drawn at.
    pub fn date_of(&self, season: f32) -> f32 {
        (season - self.cold_shift).rem_euclid(1.0)
    }

    /// How deep its winter's cold is against the island's, 0 to 1: the island's whole at a coldest
    /// month of `WHOLE_WINTER_C` or colder, none from `NO_WINTER_C`.
    pub fn depth(&self) -> f32 {
        self.depth
    }

    /// How deep in its winter's cold the region is at a date, 0 to 1, as the ground's shader's
    /// `winter` has the island's (1 in its midwinter, gone by early March and from early November):
    /// the frost on the ground and the snow line come down the hills.
    pub fn cold(&self, date: f32) -> f32 {
        let q = self.season_of(date);
        (1.0 - smoothstep(0.06, 0.2, q.min(1.0 - q))) * self.depth
    }

    /// How much snow lies on what is built and how much frost round it at a date, 0 to 1 each
    /// (`built::snow_and_frost`, the island's), as deep as the region's winter is.
    pub fn snow_and_frost(&self, date: f32) -> (f32, f32) {
        let (snow, frost) = crate::built::snow_and_frost(self.season_of(date));
        (snow * self.depth, frost * self.depth)
    }

    /// What the rivers and the lakes are multiplied by at a date (the island's `river_tint`, going to
    /// steel in its depth of winter), as deep as the region's winter is.
    pub fn river_tint(&self, look: &crate::look::Look, date: f32) -> [f32; 3] {
        look.water.river_tint(self.season_of(date)).map(|t| 1.0 + (t - 1.0) * self.depth)
    }

    /// How high the sun stands at a date on the island's scale (`look::Sun`'s `summer`): 0 as high
    /// as the island's noon sun at midwinter, 1 as at midsummer, and no further either way. On the
    /// island itself it is 0.5 less half the cosine of the phase, as it was drawn.
    pub fn sun_summer(&self, date: f32) -> f32 {
        let (low, high) = (noon(ISLAND_LAT_DEG, EARTH_TILT_DEG as f32, 0.0), noon(ISLAND_LAT_DEG, EARTH_TILT_DEG as f32, 0.5));
        ((noon(self.latitude, self.tilt, date) - low) / (high - low)).clamp(0.0, 1.0)
    }

    /// How far the island's year of growing things is ahead of the date, and of the cold, for the log.
    pub fn shifts(&self) -> (f32, f32) {
        (self.growth, self.cold_shift)
    }

    /// What the log says of it: its latitude, how far its seasons are moved from the island's, how
    /// deep its winter is and how its broadleaves go.
    pub fn said(&self) -> String {
        let (g, c) = self.shifts();
        let months = |s: f32| format!("{:+.1} months", 12.0 * s);
        let leaves = match self.leaves {
            Leaves::WithGrowth => "with the rest".to_string(),
            Leaves::Own(l) => {
                // (Lexi's phase is from the 21st of December, `living::phase_of`)
                let month = |p: f32| ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(((p + crate::living::MIDWINTER).rem_euclid(1.0) * 12.0) as usize).min(11)];
                format!("out in {}, turning in {}, bare in {}", month(l.out), month(l.turn), month(l.bare))
            }
            Leaves::Evergreen => "in leaf the year round".to_string(),
        };
        format!("the region's year at {:.1}°: what grows {} from the island's, the cold {}, its winter {:.0}% of the island's, its broadleaves {leaves}", self.latitude, months(g), months(c), 100.0 * self.depth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The island's own months give the island's own look to the day, at every phase of the year:
    /// what grows, the cold and the sun.
    #[test]
    fn the_island_s_months_are_the_island_s_year() {
        let own = RegionYear::of(ISLAND_LAT_DEG, EARTH_TILT_DEG as f32, ISLAND_TEMP_C, ISLAND_RAIN_MM);
        let island = RegionYear::island();
        for k in 0..96 {
            let d = k as f32 / 96.0;
            for y in [own, island] {
                assert!((y.isle(d) - d).abs() < 1e-4, "{d}: {}", y.isle(d));
                assert!((y.season_of(d) - d).abs() < 1e-4);
                assert_eq!(y.snow_and_frost(d), crate::built::snow_and_frost(d));
                let summer = 0.5 - 0.5 * (d * std::f32::consts::TAU).cos();
                assert!((y.sun_summer(d) - summer).abs() < 1e-4, "{d}: {} for {summer}", y.sun_summer(d));
            }
        }
        assert_eq!(own.depth(), 1.0);
    }

    /// England's months turned half a year round, as they would be south of the equator: every look
    /// half a year from the island's, and the sun as high in January as the island's in July.
    #[test]
    fn a_temperate_year_south_of_the_equator_is_half_a_year_round() {
        let half = |v: [f32; 12]| -> [f32; 12] { std::array::from_fn(|m| v[(m + 6) % 12]) };
        let south = RegionYear::of(-ISLAND_LAT_DEG, EARTH_TILT_DEG as f32, half(ISLAND_TEMP_C), half(ISLAND_RAIN_MM));
        for k in 0..48 {
            let d = k as f32 / 48.0;
            let island = (d + 0.5).rem_euclid(1.0);
            let near = |a: f32, b: f32| ((a - b + 0.5).rem_euclid(1.0) - 0.5).abs() < 1e-3;
            assert!(near(south.isle(d), island) && near(south.season_of(d), island), "{d}");
            assert!((south.sun_summer(d) - RegionYear::island().sun_summer(island)).abs() < 1e-3);
        }
        // January: no snow on the roofs, high summer's sun; July: the island's January
        assert_eq!(south.snow_and_frost(0.04), (0.0, 0.0));
        assert!(south.snow_and_frost(0.54).0 > 0.99);
        assert!(south.sun_summer(0.04) > 0.98 && south.sun_summer(0.54) < 0.02);
        // and a season held is its own: summer is drawn in January
        assert!((south.date_of(0.5) - 0.0).abs() < 1e-3 || (south.date_of(0.5) - 1.0).abs() < 1e-3);
    }

    /// Where the winter is mild the warmth hardly stops what grows, and the rains are its summer:
    /// a year wet from November to April and dry from June to August, at 21° N and never under
    /// 13 °C (planet 6's region's land), rests in its dry summer and grows in its wet winter; and has
    /// no cold to show, and its sun high the year round.
    #[test]
    fn a_mild_year_goes_by_its_rains_and_has_no_winter() {
        let t = [12.9, 13.3, 15.0, 17.7, 20.7, 23.2, 24.4, 24.1, 22.3, 19.6, 16.6, 14.2];
        let r = [74.8, 80.7, 92.5, 84.2, 57.0, 38.3, 33.5, 38.9, 58.2, 85.7, 93.2, 81.0];
        let y = RegionYear::of(20.6, EARTH_TILT_DEG as f32, t, r);
        // (the island's rest is about its midwinter, its growing about its midsummer)
        let rests = |d: f32| {
            let q = y.isle(d);
            q.min(1.0 - q) < 0.2
        };
        assert!(rests(0.58), "July: the island's {}", y.isle(0.58));
        assert!(!rests(0.08) && (y.isle(0.08) - 0.5).abs() < 0.25, "February: the island's {}", y.isle(0.08));
        assert_eq!(y.depth(), 0.0);
        for k in 0..24 {
            let d = k as f32 / 24.0;
            assert_eq!(y.snow_and_frost(d), (0.0, 0.0));
            assert_eq!(y.cold(d), 0.0);
            assert!(y.sun_summer(d) > 0.6, "{d}: {}", y.sun_summer(d));
        }
        // its season, as a player names it, is still the warmth's: summer in July
        assert!((y.season_of(0.58) - 0.5).abs() < 0.1, "{}", y.season_of(0.58));
    }

    /// A year south of the equator whose winter is cold (planet 1's land's months' mean, 26.6° S,
    /// its coldest month 4.9 °C): in January its summer, its fields' and its broadleaves', and a
    /// high sun; in July nearly the island's whole winter, its broadleaves bare. Its July sun still
    /// stands higher than the island's at the equinox, as at that latitude it does.
    #[test]
    fn a_cold_winter_south_of_the_equator_comes_in_july() {
        let t = [21.7, 20.9, 18.0, 13.9, 9.6, 6.3, 4.9, 5.7, 8.5, 12.7, 16.9, 20.2];
        let r = [68.4, 63.5, 50.6, 33.9, 23.7, 21.8, 21.5, 21.2, 23.1, 34.0, 51.0, 63.8];
        let y = RegionYear::of(-26.6, EARTH_TILT_DEG as f32, t, r);
        let summer = |q: f32| (q - 0.5).abs() < 0.1;
        assert!(summer(y.isle(0.04)) && summer(y.season_of(0.04)), "{}", y.said());
        assert!(isostate_gen::trees::in_leaf(y.leaves(0.04), 0) && !isostate_gen::trees::in_leaf(y.leaves(0.54), 0), "{}", y.said());
        assert_eq!(y.snow_and_frost(0.04), (0.0, 0.0));
        assert!(y.depth() > 0.85 && y.snow_and_frost(0.54).0 > 0.8);
        assert!(y.sun_summer(0.04) > 0.99 && y.sun_summer(0.54) > 0.5 && y.sun_summer(0.54) < 0.7);
    }

    /// A winter colder than England's is the island's whole winter, and one between England's and
    /// `NO_WINTER_C` so much of it.
    #[test]
    fn the_winter_is_as_deep_as_the_coldest_month() {
        let colder: [f32; 12] = ISLAND_TEMP_C.map(|t| t - 6.0);
        assert_eq!(RegionYear::of(55.0, 23.4, colder, ISLAND_RAIN_MM).depth(), 1.0);
        let milder: [f32; 12] = ISLAND_TEMP_C.map(|t| t + 3.0);
        let d = RegionYear::of(45.0, 23.4, milder, ISLAND_RAIN_MM).depth();
        assert!(d > 0.1 && d < 0.9, "{d}");
        let mild: [f32; 12] = ISLAND_TEMP_C.map(|t| t + 7.0);
        assert_eq!(RegionYear::of(40.0, 23.4, mild, ISLAND_RAIN_MM).depth(), 0.0);
    }

    /// On the equator the noon sun is high the year round, and at the island's latitude on a planet
    /// of no tilt it stands at the island's equinox.
    #[test]
    fn the_sun_stands_as_high_as_the_latitude_and_the_date_put_it() {
        let flat = [26.0; 12];
        let eq = RegionYear::of(0.0, 23.4, flat, [200.0; 12]);
        assert!((0..12).all(|m| eq.sun_summer(m as f32 / 12.0) == 1.0));
        let upright = RegionYear::of(ISLAND_LAT_DEG, 0.0, ISLAND_TEMP_C, ISLAND_RAIN_MM);
        assert!((0..12).all(|m| (upright.sun_summer(m as f32 / 12.0) - 0.5).abs() < 1e-3));
    }
}
