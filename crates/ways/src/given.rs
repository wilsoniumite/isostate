//! What is given about boats, loads, traffic and earthworks and follows from nothing here.
//!
//! The ways are asked from everywhere and are told no `Givens`, like the land, so what
//! stands here is used as it stands. The list is shown with the others on the page of
//! rules. What the land has settled already (how deep a barge floats, how steep a bank
//! lies) is read from the land, as `land::BATTER` and its like, so that it is settled once.

base::givens! { pub GIVENS:
    // Boats and water
    /// Depth at which an empty barge floats. Between this and a laden barge's draught it
    /// carries a part of its load.
    FLOATS_M = 0.35, "m", Unchecked, "flat river boats of 1800 drew a foot or so when empty";
    /// A river on which boats carry less than this part of a year's full loads is left to
    /// the carts. Not a wall: at a tenth of its load a boat is dearer than a wagon beside it.
    BOAT_LEAST = 0.1, "share", WorkedOut, "a boat's cost for a tonne beside a wagon's, facts/ways.toml";
    /// Days in which water a metre deep comes most of the way to the warmth of the air above it.
    COOLS_DAYS = 2.4, "days/m", WorkedOut, "4.2 MJ for a degree in a cubic metre, and about 20 W lost from a square metre for each degree that the air is colder";
    /// Degrees below nought at which salt water freezes.
    SALT_FREEZES_C = 1.8, "°C", Unchecked, "sea water of 33 parts in a thousand";
    /// Ice after one day of frost of one degree. It grows with the root of days and degrees.
    ICE_GROWS_CM = 1.7, "cm", Unchecked, "Stefan's rule, 1891; Michel 1971 gives 3.5 for clean ice, 1.7 to 2.4 for a lake under snow and 1.4 to 1.7 for a river under snow";
    /// Ice that a degree above nought takes off in a day.
    ICE_MELTS_CM = 0.5, "cm", Unchecked, "about 5 mm of water for a degree and a day, as for snow and glaciers";
    /// Ice through which no laden boat goes.
    ICE_STOPS_CM = 5.0, "cm", Chosen, "a guess: men with poles and a barge with an iron bow break less, and are cut by it";
    /// How far the warmth of one winter strays from that of the usual one.
    WINTERS_STRAY_C = 1.8, "°C", Unchecked, "Central England 1.3, Berlin about 2.2, both from December to February";
    /// Water of a usual lake, and of the sea within reach of a harbour, that takes part in the cooling.
    LAKE_DEEP_M = 8.0, "m", Chosen, "a guess: most lakes are shallow, and freeze from the shore";
    SHORE_DEEP_M = 20.0, "m", Chosen, "a guess: the water over which boats go along a coast";
    /// A boat that takes less than this in some month of a usual year is not counted on by whoever has to
    /// have his load in that month.
    ALWAYS_LOADS = 0.35, "share", Chosen, "a guess: at a third of a load a boat costs what a cart does on a fair road";
    /// Length over which the fall of a river is looked at when rapids are searched for.
    RAPIDS_M = 800.0, "m", Chosen, "shorter ones are hauled over with a rope";
    /// A calm stretch shorter than this between two rapids is of no use to a boat.
    CALM_KM = 1.5, "km", Chosen, "loading twice for less is never worth it";
    /// About how far apart boats find a place to land on a river, a lake or a coast.
    LANDING_KM = 8.0, "km", Chosen, "an hour's cart from the farthest spot between two";
    /// A lane is drawn between two landings when going by the others is longer by this.
    LANE_ROUND = 1.15, "ratio", Chosen, "fewer lanes to look through, and none much too long";
    /// Work of loading on a bare beach or bank beside a quay. The files give the quay's.
    BEACH = 2.5, "times", Chosen, "over the side into a small boat, and from that through the surf. It stands for all that a harbour saves, tides waited for and larger ships among it. The handling alone was hardly dearer: in 1830 a ton of coal went by boat to a ship lying off for 24.1 pence, and to one in a harbour for 22.9";
    /// Farther than this from every coast a lane runs over the open sea, which can be made wider than it is on
    /// the map ([`crate::Ways::widen_sea`]).
    OFFSHORE_KM = 10.0, "km", Chosen, "a guess: a boat with that much water on both sides no longer runs for the shore when the wind turns";
    /// How far a quay may lie from the lane or river it opens on to.
    QUAY_NEAR_KM = 12.0, "km", Chosen, "a harbour in a bay, with the lane outside";
    /// Water a boat takes down with it through a lock of the usual size.
    LOCK_M3 = 280.0, "m3", WorkedOut, "a chamber of 25 m by 4.5 m with a rise of 2.5 m, facts/builds/ways.toml";
    /// Share of a stream in its driest month that a canal may lead away.
    FEED_SHARE = 0.5, "share", Chosen, "mills and meadows below want the rest";
    /// How far water is led to the top of a canal.
    FEED_KM = 5.0, "km", Unchecked, "feeders of English summit canals were some miles long";
    /// What the ditches beside a canal bring by themselves where no stream lies above it.
    TRICKLE_M3_S = 0.01, "m3/s", Chosen, "rain on a few square kilometres";

    // Loads on the move
    /// What it costs to walk a beast to market beside a pack horse with the same weight.
    WALKS = 0.06, "ratio", WorkedOut, "one drover to some 20 beasts at 2 km/h, against a pony with 85 kg at 3.6";
    /// Up to so far a cart comes over the ground to the door, and nothing is loaded twice.
    DOOR_M = 400.0, "m", Chosen, "a yard's own track";
    /// How much longer a track over open ground is than the straight line.
    WINDS = 1.2, "ratio", Chosen, "between tract and tract; what lies across is reckoned apart";
    /// Metres along that a metre up is worth on open ground, for finding tracks.
    OPEN_CLIMB = 8.0, "m/m", WorkedOut, "the pack horse in facts/ways.toml";
    /// Waiting for a ferry and getting on and off, as kilometres of road.
    FERRY_KM = 3.0, "km", Chosen, "most of an hour at a cart's pace";
    /// Wading a ford, as kilometres of road, the days of high water spread over all.
    FORD_KM = 0.4, "km", Chosen, "a few minutes, and some weeks in winter when nobody crosses";
    /// Water that a cart can wade, in an ordinary month.
    FORD_M = 0.6, "m", Unchecked, "up to the axle";
    /// How much of a way one traveller takes, as tonnes of load.
    PERSON_T = 0.1, "t", WorkedOut, "a coach or a train with its seats, against a wagon or a train with its load, facts/ways.toml";

    // Traffic
    /// Days over which what passes is smoothed.
    GLIDE_DAYS = 30.0, "days", Chosen, "about a month, as on the board";
    /// How much slower a way is that is just full. Beyond that it grows with the fourth
    /// power, and so do the queues.
    CROWDS = 0.15, "share", Unchecked, "United States Bureau of Public Roads, 1964";
    /// A change in how a way feels is noted once it is larger than this.
    NOTICED = 0.03, "share", Chosen, "less than a carter can tell from one day to the next";

    // Wear
    /// How much dearer hauling is on a way in ruins than on the same way new.
    ROUGH = 1.0, "share", Chosen, "holes, mud and slow orders: about twice the pull";
    /// Tonnes a day that keep a path or an earth road half open. Ten that weigh nothing
    /// but themselves count as one.
    TREAD_T = 0.5, "t a day", Chosen, "five people a day";
    /// Years in which feet and wheels open an overgrown track again.
    HEALS_YEARS = 0.5, "years", Chosen, "a season";
    /// A way as worn as this can no longer be told from the ground beside it.
    GONE = 0.05, "share", Chosen, "a line in the grass";
    /// How much faster a way wears that is full, beside an empty one.
    FULL_WEARS = 1.0, "share", Chosen, "half of the wear is frost and rain, half wheels";

    // Laying a line
    /// While a line is looked for it seems dearer than it turns out when its corners are drawn
    /// in and all its heights chosen together. By so much the search looks past what may be
    /// spent; the finished plan has to keep to it.
    LOOKS_DEARER = 1.5, "times", Chosen, "a guess, on the side of looking a little too long";
    /// Hours to dig, cart and place a cubic metre of earth by hand, to turn hours of draining
    /// into digging.
    DIG_HOURS = 4.0, "h/m3", ReadBefore, "3.85, dug, carted and placed by hand (W. M. Gillespie, Roads and Railroads, 1847; G. L. Vose 1857). Design page 8 rounds it to four";
    /// Metres a cutting in rock goes sideways for each metre up.
    ROCK_LEANS = 0.25, "ratio", Unchecked, "one in four was usual in sound rock";
    /// Water that one boat on its rope, with its two landings, serves. Where it is wider there
    /// are more boats, and so many times the crew.
    FERRY_SERVES_M = 400.0, "m", Chosen, "a guess: over with a cart, off, on and back within half an hour";
    /// Of the strip that a wire or a pipe asks for, so much is paid for as if it were bought. The
    /// rest is ploughed and grazed as before, under the wire and over the pipe.
    WAYLEAVE = 0.05, "share", Chosen, "a guess: the feet of the masts are under one in a hundred of the strip; the rest is for a field that one may not build on";
    /// Earth is wheeled no further along a line than this. Beyond, a cutting is tipped beside it
    /// and a bank dug from the fields at its foot.
    HAUL_M = 540.0, "m", WorkedOut, "a cubic metre tipped and another brought are twice 1.8 t at 1.5 h/t; wheeling one takes an hour for each 100 m (land/src/given.rs)";
    /// The steepest slope up which wagons are wound on a rope.
    ROPE_STEEPEST = 0.25, "ratio", Unchecked, "from memory: most inclines of the Stockton and Darlington and of the Cromford and High Peak line rose by one in eight to one in thirty, those of quarries by one in four and more";
    /// What it takes to hang a train on the rope and to put it together again, as kilometres of line.
    ROPE_KM = 4.0, "km", Chosen, "a guess: some twenty minutes at the pace of an early goods train, at both ends together";
    /// Metres between water and the way over it.
    CLEAR_M = 4.0, "m", Chosen, "room for a flood; a boat with its mast down";
    /// How far a bridge goes on over each bank.
    ABUT_M = 5.0, "m", Chosen, "the abutment";
    /// A turn of one radian holds a train back as much as climbing so many metres,
    /// however wide the curve is.
    BEND_M = 0.65, "m", Unchecked, "Röckl: 650 over the radius, kilograms for a tonne, times the length of the curve";
    /// A curve so many times the tightest is as good as straight.
    EASY_CURVE = 4.0, "times", Unchecked, "main lines had curves of a kilometre where sidings had 250 m";
    /// The two mouths of a tunnel or the two ends of a viaduct, as metres of it.
    PORTAL_M = 30.0, "m", Chosen, "wing walls and the deep cutting before them";
    /// Water in a canal.
    CHANNEL_DEEP_M = 1.5, "m", Unchecked, "facts/builds/ways.toml, canal_metre: from memory of Brindley's canals, 13 metres wide at the water and 1.5 deep";
    /// Of the strip that a canal takes, what is not water: the towpath and the edge on the other side, as far as they are not on its banks.
    CHANNEL_EDGE_M = 1.0, "m", Unchecked, "the same: a strip of 14 metres with 13 of water";
    /// The most that one lock raises a boat.
    LOCK_RISE_M = 3.2, "m", Unchecked, "usual rises were 2 to 3 m";
    /// Canal that a lock takes up with its approaches.
    LOCK_LONG_M = 50.0, "m", Unchecked, "a chamber of 25 m and as much for the gates and the boat that waits";
    /// The same of one in a flight, where the upper gates of each are the lower gates of the next.
    FLIGHT_LONG_M = 28.0, "m", Unchecked, "from memory: a chamber of 25 m and a wall. The Five Rise at Bingley (1774) lifts boats 18 m within 98 m, five locks of 20 m each";
    /// A way under this one, or over it, has so much room.
    PASSES_M = 5.0, "m", Unchecked, "a loaded wagon under a bridge";
    /// So much higher or lower than a lane a railway may lie where that goes over it through a gate.
    GATE_M = 2.0, "m", Chosen, "a short ramp on either side; the picture puts its gates up to the same height";
    /// Two ways of one sort that meet at about the same height are joined there.
    SAME_LEVEL_M = 3.0, "m", Chosen, "a ramp";
}

/// How much slower a way is that is so full.
pub(crate) fn slowed(full: f64) -> f64 {
    let f = full.max(0.0);
    1.0 + CROWDS.value * f * f * f * f
}
