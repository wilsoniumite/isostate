//! The new game the start page's choices make, as the globe is asked for it
//! (start_page/globe.rs) and as `Game::begin_with` lays it: its planet, its
//! start and its region.
//!
//! Until 20 December 2026 this module drew the start page's small map of the
//! region and its planet, beside the planet settings. That screen went when
//! the globe became the only place a planet and its region are seen and
//! chosen (Stella, 20 December 2026: "planet generator should always be the
//! globe/flat view, the planet settings screen should go"), and the map with
//! it. The module keeps its name for what is left.

use isostate_core::island::Island;
use isostate_core::params::{Params, Rules};

/// A cell's area, km² (a cell is 2 km square).
pub const CELL_KM2: f64 = 4.0;

/// The new game the page's choices make: everything that changes its land or its towns.
#[derive(Clone, Debug, PartialEq)]
pub struct MapAsk {
    pub seed: u64,
    /// the start, by its word (`isostate_core::landfall::STARTS`)
    pub start: &'static str,
    /// the settings as the command line will say them (`Choices::island_said`)
    pub island: Island,
}

/// The rules a new game with these choices begins on, as `Game::begin_with` lays them.
pub fn params_for(ask: &MapAsk) -> Result<Params, String> {
    let mut p = isostate_core::save::params(Rules::Game, ask.seed);
    isostate_core::landfall::set_start(&mut p, ask.start)?;
    ask.island.set(&mut p)?;
    Ok(p)
}

/// A latitude and longitude in degrees as the page writes them: "21° N, 142° E".
pub fn lat_lon_words(lat: f64, lon: f64) -> String {
    let (ns, ew) = (if lat < 0.0 { "S" } else { "N" }, if lon < 0.0 { "W" } else { "E" });
    format!("{:.0}\u{00b0} {ns}, {:.0}\u{00b0} {ew}", lat.abs(), lon.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The globe's knobs and the region's place go into the rules the game is laid on.
    #[test]
    fn the_choices_are_the_rules_the_game_is_laid_on() {
        let ask = MapAsk { seed: 11, start: "landfall", island: Island::parse("rain=1.5,lat=20,lon=-30").unwrap() };
        let p = params_for(&ask).unwrap();
        assert!(p.start.landfall && p.seed == 11);
        // each start by its word (20 December 2026): the game's own, half settled, and the island settled whole
        let half = params_for(&MapAsk { start: "half", ..ask.clone() }).unwrap();
        assert!(half.start.half && !half.start.landfall && half.frontier.enabled);
        let whole = params_for(&MapAsk { start: "settled", ..ask.clone() }).unwrap();
        assert!(!whole.start.half && !whole.start.landfall && !whole.frontier.enabled);
        assert_eq!((p.land.globe.knobs.get("rain"), p.land.globe.lat, p.land.globe.lon), (Some(&1.5), Some(20.0), Some(-30.0)));
        assert_eq!(lat_lon_words(20.4, -30.6), "20\u{00b0} N, 31\u{00b0} W");
        assert_eq!(lat_lon_words(-0.2, 0.0), "0\u{00b0} S, 0\u{00b0} E");
    }
}
