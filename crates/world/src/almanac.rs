//! The weather of a region without anybody living in it: for whoever wants to see sixty harvests in
//! a second, or to hold the rule against real ones.

use base::*;
use board::{Board, Look};
use books::Books;
use facts::Catalogue;
use land::Land;
use planet::{Planet, Region};
use ways::Ways;

pub use fields::{Almanac, Harvest, dunged};

/// How many people the land feeds on which a spot lies, from sea to sea, as the calendar begins: by the sum
/// that settles an old country.
pub fn feeds(land: &Land, facts: &Catalogue, at: Spot) -> f64 { towns::fed(land, facts, &towns::Harvest::of_old(facts), &towns::from_sea_to_sea(land, at)) }

/// How many people each tract would feed then, if all of it were held; and each land of a region by the first of its tracts.
pub fn feeds_by_tract(land: &Land, facts: &Catalogue) -> Vec<f64> { towns::feeds(land, facts, &towns::Harvest::of_old(facts)) }
pub use towns::lands;

/// Which tracts are old country as a region begins, and where its towns stand, before anything else of the first day is thought out.
pub fn old_country(land: &Land, facts: &Catalogue, givens: &Givens, beginning: &board::Beginning) -> board::Opening {
    towns::plan(land, &Ways::from_water(land, facts), facts, givens, beginning, Chance::new(beginning.seed))
}

/// The land of a region and its almanac for some years, under the luck of a game of this number.
pub fn almanac(planet: &Planet, region: &Region, facts: &Catalogue, givens: &Givens, seed: u64, years: [i32; 2]) -> (Land, Almanac) {
    let land = Land::cut(planet, region, facts);
    let ways = Ways::from_water(&land, facts);
    let (board, books) = (Board::default(), Books::default());
    let look = Look { day: Day::FIRST, facts, givens, board: &board, books: &books, land: &land, ways: &ways, chance: Chance::new(seed) };
    let almanac = Almanac::of(&look, years[0], years[1]);
    (land, almanac)
}
