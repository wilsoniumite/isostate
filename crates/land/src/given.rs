//! What is given about ground, water and earthworks and does not follow from the planet.
//!
//! `Land` is asked from everywhere and is told no [`Givens`], so what stands here is used
//! as it stands. The list is shown with the others on the page of rules.

use crate::StreetPlan;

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
    LAPSE_C_KM = 6.5, "°C/km", Read, "design page 4";

    // Earthworks. Hours only choose the best level and put plots in order; the bill is
    // made by `cost` from the amounts.
    /// Metres a bank or a cutting goes sideways for each metre up.
    BATTER = 1.5, "ratio", Unchecked, "usual for earth";
    /// Hours by hand to spread and ram a cubic metre of filling.
    FILL_HOURS = 1.0, "h/m3", Unchecked, "design page 8 has four hours for digging, carting and placing together";
    /// Hours to cart a cubic metre a hundred metres by barrow.
    CARRY_HOURS = 1.0, "h/m3 for 100 m", Unchecked, "the rest of the same four hours";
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
    };
    g.value as f32
}
