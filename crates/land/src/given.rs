//! What is given about ground, water and earthworks and does not follow from the planet.
//!
//! `Land` is asked from everywhere and is told no [`Givens`], so what stands here is used
//! as it stands. The list is shown with the others on the page of rules.

use crate::StreetPlan;
use base::maths;

base::givens! { pub GIVENS:
    // The net
    /// Metres between neighbours on the net of the region, about.
    NET_M = 175.0, "m", Chosen, "fine enough for one hillside, wide enough for three million points";
    /// How far the surface goes on beyond the region, so that no view ends at a wall.
    BEYOND_KM = 5.0, "km", Chosen, "about what one sees from a hill near the border";
    /// How high small hills are beside what the slope they stand on climbs over the same
    /// length, in the hardest rock.
    ROUGH = 0.12, "ratio", Chosen, "by eye; soft rock and deep cover take most of it away";
    /// Unevenness of ground that is level at large, rise over run.
    UNEVEN = 0.0012, "ratio", Chosen, "a fifth of a metre between points 175 m apart";
    /// How far a river on soft flat ground swings to the side, beside the length it runs.
    SWING = 0.28, "ratio", Chosen, "design page 4: loops several times as wide as the river";

    // Cutting into tracts
    /// Water falling on so much ground makes a stream that parts hillsides.
    STREAM_M2 = 900_000.0, "m2", Chosen, "gives hillsides of a third to half a square kilometre to begin with";
    /// A tract on a plain, about.
    PLAIN_M2 = 1_900_000.0, "m2", Chosen, "so that a region of 80,000 km2 has about 60,000 tracts";
    /// A tract in broken country, about.
    BROKEN_M2 = 700_000.0, "m2", Chosen, "one side of a small valley";
    /// A piece of open water, about. Nobody ploughs it.
    SEA_M2 = 16_000_000.0, "m2", Chosen, "a morning's fishing";
    /// Ground flatter than this, rise over run, is a valley floor or a plain.
    FLOOR_SLOPE = 0.03, "ratio", Chosen, "about where water stops cutting and begins to lay down";
    /// Ground steeper than this is hard to plough.
    HILL_SLOPE = 0.15, "ratio", Unchecked, "ploughing across a slope gets dangerous near 15 in 100";
    /// How unlike two pieces are for a whole step in goodness of soil.
    UNLIKE_SOIL = 3.0, "points", Chosen, "a guess, in points of unlikeness";
    /// How unlike two pieces are for lying on different rock.
    UNLIKE_ROCK = 0.6, "points", Chosen, "a guess, in points of unlikeness";
    /// How unlike two pieces are for a whole step in slope.
    UNLIKE_SLOPE = 4.0, "points", Chosen, "a guess, in points of unlikeness";
    /// How unlike two pieces are for a kilometre of height.
    UNLIKE_HEIGHT = 5.0, "points a km", Chosen, "a guess, in points of unlikeness";
    /// How unlike two pieces are for having a stream between them all along.
    UNLIKE_STREAM = 0.5, "points", Chosen, "a guess, in points of unlikeness";

    // Getting denser
    /// So much ground has to be reckoned in the wrong half before a tract is split.
    SPLIT_FROM_M2 = 60_000.0, "m2", Chosen, "a large works or six streets; see the study in split.rs";
    /// No child is smaller than this.
    CHILD_M2 = 30_000.0, "m2", Chosen, "a city block or two";
    /// How deep a street's houses, yards and gardens reach on each side.
    STREET_DEEP_M = 40.0, "m", Unchecked, "a plot of a terrace is some 25 to 40 m deep";

    /// Years for which one can see where a fallen house stood.
    WALLS_STAND = 60.0, "years", Unchecked, "from memory: nettles and the foot of a wall two generations after a village was left";

    // Water
    /// Water a stream carries before it is reckoned as a river.
    RIVER_FROM = 0.2, "m3/s", Chosen, "enough for a small mill; some 15 km2 of rainy country";
    /// Metres of width for the root of the flow in the month of high water.
    WIDE = 4.0, "m", Unchecked, "Leopold and Maddock: width grows as the root of the flow, by about 4 to 5";
    /// Manning's number for a natural bed.
    BED_ROUGH = 0.035, "s/m^(1/3)", Unchecked, "textbook value for a clean winding stream";
    /// Ground lower than this above the sea feels the tide in its rivers.
    TIDE_M = 2.0, "m", Chosen, "half of a middling tide";
    /// How much wider a river is where the tide comes in.
    ESTUARY = 3.0, "times", Chosen, "by eye";
    /// Depth a laden barge needs.
    BOATS_DEEP_M = 1.0, "m", Unchecked, "river barges of 1800 drew about a metre";
    /// Width a barge needs to pass another.
    BOATS_WIDE_M = 9.0, "m", Unchecked, "two barges of four metres";

    // Sky
    /// How much colder a kilometre higher is.
    LAPSE_C_KM = 6.5, "°C/km", Unchecked, "design page 4";

    // Earthworks. Hours only choose the best level and put plots in order; the bill is
    // made by `cost` from the amounts.
    /// Metres a bank or a cutting goes sideways for each metre up.
    BATTER = 1.5, "ratio", Unchecked, "usual for earth";
    /// Hours by hand to spread and ram a cubic metre of filling.
    FILL_HOURS = 1.0, "h/m3", Unchecked, "digging, carting and placing by hand together take 3.85 (Gillespie 1847, Vose 1857): with two for the digging and one for the carrying this is what is left";
    /// Hours to wheel a cubic metre a hundred metres in a barrow, and back empty.
    WHEEL_HOURS = 2.2, "h/m3 for 100 m", ReadBefore, "12.8 hours for a tonne and a kilometre (W. J. M. Rankine, A Manual of Civil Engineering, 1862, art. 194, p. 337), at 1.7 tonnes a cubic metre";
    /// One stage of the barrow. What goes further goes on by horse and cart.
    STAGE_M = 33.5, "m", ReadBefore, "110 feet, the same page of Rankine: as far as a barrow goes while the next is filled";
    /// Hours to cart a cubic metre another hundred metres, the horse with its driver.
    CART_HOURS = 0.43, "h/m3 for 100 m", ReadBefore, "a cent for a cubic yard and a hundred feet, at a dollar for ten hours (G. L. Vose, Handbook of Railroad Construction, 1857)";
    /// Hours to bring in or take away a tonne that is over.
    OVER_HOURS_T = 1.5, "h/t", Unchecked, "a cart, a mile and back";
    /// Tonnes in a cubic metre of filling.
    FILL_T_M3 = 1.8, "t/m3", Unchecked, "rammed earth";
    /// What loose ground carries under a wall where its rock is not known.
    SOFT_BEARS = 10.0, "t/m2", Unchecked, "firm clay";
    /// Tonnes one pile carries on rock.
    PILE_T = 30.0, "t", Unchecked, "a timber pile a foot thick";
    /// Tonnes a metre of pile holds by its sides alone.
    PILE_T_M = 3.0, "t/m", Unchecked, "about 3 t for a square metre of its skin";
    /// Hours to drive a metre of pile.
    PILE_HOURS_M = 2.0, "h/m", Unchecked, "a gang with a drop weight";
    /// A step at the edge lower than this is a bank; a higher one needs a wall.
    WALL_FROM_M = 1.5, "m", Chosen, "a bank takes no more than a couple of metres of the plot";
    /// Hours for a square metre of retaining wall, one metre high; more by height.
    WALL_HOURS_M2 = 8.0, "h/m2", Unchecked, "a mason and his labourer";
    /// Ground wetter than this has to be drained before anybody builds, 0 dry to 1 marsh.
    DRAIN_FROM = 0.6, "share", Chosen, "between a wet meadow and a marsh";
    /// Hours to drain a square metre.
    DRAIN_HOURS = 0.05, "h/m2", Unchecked, "five hundred hours a hectare";
    /// Hours to pull down a house and find its people another.
    HOUSE_HOURS = 1500.0, "h", Unchecked, "a cottage takes about that to build";
    /// Hours to sink a metre of shaft.
    SINK_HOURS_M = 100.0, "h/m", Unchecked, "for putting plots over a bed in order only";

    // Frontage, both walls counted
    /// Metres of street a house takes on an old road, a lane, in a row, on a grid, a
    /// curved street, a close and a quay.
    FRONT_OLD_M = 9.0, "m", Unchecked, "burgage plots were 5 to 10 m wide";
    /// Metres of lane a house takes.
    FRONT_LANE_M = 16.0, "m", Unchecked, "a cottage and its garden";
    /// Metres of row a house takes.
    FRONT_ROW_M = 5.0, "m", Unchecked, "a terrace house";
    /// Metres of a grid street a house takes.
    FRONT_GRID_M = 12.0, "m", Unchecked, "lots of 25 to 50 feet";
    /// Metres of a curved street or a close a house takes.
    FRONT_CURVE_M = 10.0, "m", Unchecked, "half of a pair with its side path";
    /// Metres of quay a house takes.
    FRONT_QUAY_M = 8.0, "m", Unchecked, "a merchant's house and store";
    /// Metres of market place a house takes.
    FRONT_MARKET_M = 8.0, "m", Unchecked, "the front of an inn or a draper's";

    // From the middle of a street to the walls
    /// Metres from the middle of an old road through a town to its houses.
    HALF_OLD_M = 6.5, "m", Unchecked, "high streets are 10 to 18 m wide";
    /// Metres from the middle of a lane to its houses.
    HALF_LANE_M = 4.2, "m", Unchecked, "two carts pass, just";
    /// The same in a row.
    HALF_ROW_M = 5.0, "m", Unchecked, "by-laws of the 1850s asked for 30 feet, those of the 1870s for 36";
    /// The same on a grid.
    HALF_GRID_M = 6.5, "m", Unchecked, "a street of 40 to 50 feet";
    /// The same on a curved street, without the front gardens.
    HALF_CURVE_M = 5.5, "m", Unchecked, "a carriageway of 6 m with a path on either side";
    /// The same on a close.
    HALF_CLOSE_M = 4.8, "m", Unchecked, "a little less, since nobody goes through";
    /// The same on a quay: carts, cranes and ropes.
    HALF_QUAY_M = 8.0, "m", Unchecked, "goods lie there until they are fetched";
    /// The same on a market place.
    HALF_MARKET_M = 19.0, "m", Unchecked, "four rows of stalls and a cart on each side";

    /// Metres of bank on either side of a stream that nobody builds on, and never more than
    /// half as much as the stream is wide.
    BANK_M = 6.0, "m", Chosen, "a path and the winter's flood";

    // ---------------------------------------------------------------- sun and wind for power
    /// Of the wind over open water, what is left of it at the hub of a tall turbine by the shore, in
    /// the country behind it, and how much of it comes back with every hundred metres of height.
    WIND_BY_SEA = 0.95, "share", Unchecked, "from memory: 7 to 8 m a second a hundred metres over western coasts";
    WIND_INLAND = 0.72, "share", Unchecked, "from memory: 5 to 6.5 m a second a hundred metres over the plains behind them";
    WIND_ON_HEIGHTS = 0.04, "share for 100 m", Chosen, "a guess; ridges have half as much again as the valley";
    /// How clear the sky is over a desert, and how much of that rain can take away.
    CLEAR_SKY = 0.73, "share", Unchecked, "from memory: about 0.7 of the sun reaches the ground in the Sahara";
    CLOUDS_TAKE = 0.42, "share", WorkedOut, "so that England gets 0.43 of it, Madrid 0.52 and a rain forest 0.41, from memory of the maps";
    /// Full hours that a square metre's kilowatt of panels gives of each kilowatt hour on the level.
    PANELS_KEEP = 0.88, "share", Unchecked, "from memory: a fifth lost to heat, dust and wires, and a tenth won by tilting them";
}

/// Metres of street that one house takes.
pub(crate) fn front_m(plan: StreetPlan) -> f32 {
    let g = match plan {
        StreetPlan::OldRoad => &FRONT_OLD_M,
        StreetPlan::Lane => &FRONT_LANE_M,
        StreetPlan::Row => &FRONT_ROW_M,
        StreetPlan::Grid => &FRONT_GRID_M,
        StreetPlan::Curve | StreetPlan::Close => &FRONT_CURVE_M,
        StreetPlan::Quay => &FRONT_QUAY_M,
        StreetPlan::Market => &FRONT_MARKET_M,
    };
    g.value as f32
}

/// Metres from the middle of a street to the walls.
pub(crate) fn half_m(plan: StreetPlan) -> f32 {
    let g = match plan {
        StreetPlan::OldRoad => &HALF_OLD_M,
        StreetPlan::Lane => &HALF_LANE_M,
        StreetPlan::Row => &HALF_ROW_M,
        StreetPlan::Grid => &HALF_GRID_M,
        StreetPlan::Curve => &HALF_CURVE_M,
        StreetPlan::Close => &HALF_CLOSE_M,
        StreetPlan::Quay => &HALF_QUAY_M,
        StreetPlan::Market => &HALF_MARKET_M,
    };
    g.value as f32
}

/// Metres from bank to bank of a stream so wide.
pub fn bed_of(wide_m: f32) -> f32 { wide_m + 2.0 * (wide_m / 2.0).min(BANK_M.value as f32) }

/// The ground one entry of the builds takes along a street: metres of its front, how far its
/// plot goes back, and how many homes stand in it side by side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotOf { pub front_m: f64, pub deep_m: f64, pub homes: f64 }

/// Everybody who asks how a house lies on its plot asks here: whoever lays out a street, and
/// whoever draws it. A row of small houses has narrow plots, a villa a broad one, and a block
/// round a court is as deep as it is wide.
pub fn plot_of(b: &facts::Build) -> PlotOf {
    /// Rooms of a usual home, for telling a street of houses from one large one.
    const A_HOME: f64 = 5.0;
    /// A plot is two and a half times as deep as it is broad, one that is mostly walls less.
    const DEEPER: f64 = 2.5;
    /// Nobody walks further than this from the street to the end of a garden.
    const LONGEST_M: f64 = 70.0;
    let m2 = (b.floor_m2 + b.yard_m2).max(1.0);
    // Two storeys and fifty rooms are ten houses side by side.
    let homes = if b.storeys[1] <= 3 && b.rooms > 3.0 * A_HOME { (b.rooms / A_HOME).round() } else { 1.0 };
    let each = m2 / homes;
    let deeper = if b.floor_m2 / homes > 0.5 * each && each > 400.0 { 1.0 } else { DEEPER };
    let front = maths::sqrt(each / deeper).max(each / LONGEST_M).max(4.0) * homes;
    PlotOf { front_m: front, deep_m: m2 / front, homes }
}
