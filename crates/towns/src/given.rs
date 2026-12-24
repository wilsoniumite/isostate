//! What is given about towns, streets and houses and does not follow from anything else.

pub use cost::given::{FAR_KM, TOWN_TRIPS};

base::givens! { pub GIVENS:
    // What a market costs and what it saves. The same sum plans the old country, founds a
    // town and ends one.
    /// Hands for each trade that a full market has. In a small town there is one seller of a thing. Where a full
    /// market is there are two who compete, each with a hand beside him, and between them they keep a boy.
    HANDS_A_TRADE = 5.0, "hands", WorkedOut, "comparison/reading/markets.md: two hands to a shop (a shop to 43 people in 1759, 17 to 23 people to a dealing hand), and a second doctor or druggist where 2,000 people buy, four times as many as keep the first (Bresnahan and Reiss 1991), of whom a full market has 15,000. A real town had 50 to 120 trades (Gloucester 1791)";
    /// Hands that a full market needs beside its dealers: weights, council, court, bank, post
    /// and inns.
    HALL_HANDS = 70.0, "hands", Chosen, "TOY.md: a guess";
    /// Hands without whom nobody comes even to a post: an inn, a smith, a baker, a carrier, a
    /// clerk who sees to the weights. It is enough where nobody can go anywhere else.
    FIRST_HANDS = 24.0, "hands", Chosen, "a guess at the smallest market towns of England; two or three to each of ten trades";
    /// Of the hands of a full market, those who have to be there before it is one.
    MOST_OF_THEM = 0.6, "share", Chosen, "a guess: with a third of the trades missing one goes to the next town for the rest, and for everything else on the same day";
    /// The part of a hall that has to stand before a market is held in it.
    OPENS_AT = 0.5, "share", Chosen, "a guess: paving, pillars and stalls come first, and markets were held under the sky for centuries";
    /// People who keep a full market busy, if they have it at their door. The same later on,
    /// when people buy more kinds of things, and more of each.
    FEEDS_A_MARKET = 15000.0, "people", Chosen, "TOY.md: some 600 hands, 25 heads to each; from memory, a shop to 40 people in 1759 with two hands in it";
    /// The same for a post.
    FEEDS_A_POST = 600.0, "people", WorkedOut, "24 hands, 25 heads to each as for a full market";
    /// How far from a market place people have it at their door.
    AT_THE_DOOR_KM = 3.0, "km", Chosen, "TOY.md: forty minutes on foot, so they come for every small thing";
    /// Journeys to market a year for each head on the land, one of a household going for all.
    /// The village does the weekly errand.
    MARKET_TRIPS = 2.0, "journeys a head a year", Chosen, "TOY.md: a farm family of four or five goes some nine times a year";
    /// Tonnes that each head on the land sends to market and fetches from it in a year. Its
    /// own bread and firewood never go there.
    TONNES_A_HEAD = 0.6, "t a year", Chosen, "TOY.md: a third of a tonne of corn sold, the rest salt, iron, cloth and beasts";
    /// The same two for whoever lives from a works or a pit, and buys all their bread.
    WORKS_TRIPS = 6.0, "journeys a head a year", Chosen, "a household of four or five goes every second week";
    WORKS_TONNES = 1.0, "t a year", Unchecked, "half a tonne of food, the rest fuel, beer, cloth and iron";
    /// A usual way to market. It only says which carrier takes the least work, one that is quickly
    /// loaded or one that goes cheaply once it is.
    MARKET_KM = 25.0, "km", Chosen, "TOY.md: 25 km from the edge of a town's country to its middle";
    /// Hours for a tonne of something that cannot be followed to the ground: fetched, cut to
    /// size and brought.
    PLAIN_HOURS = 30.0, "h/t", Chosen, "used on the first day only, when nothing has a price";
    /// How much longer a road is than the flight of a crow.
    WINDS = 1.25, "ratio", Unchecked, "usual for country roads";
    /// Of the way beyond which nobody goes to market (`FAR_KM`), how near a better one has to be before
    /// a post gives way to it. What was founded because nobody could reach another is not given up for
    /// a bend less in the road.
    GIVES_WAY = 0.9, "share", Chosen, "roads to one place differ by about a tenth in length, and from year to year another of them is the cheapest";
    /// What an hour of one's own at the hearth or the well is worth, beside an hour's pay. What an
    /// hour on the way is worth stands in `cost`.
    CHORE_WORTH = 0.4, "ratio", Chosen, "a guess: less than an hour in the field, since it falls between other work";
    /// People who live from the work of one pair of hands.
    HEADS_A_HAND = 2.2, "heads", Unchecked, "nine in twenty people worked for a living in England about 1800";
    /// Years over which a market town that is no longer worth its keep is waited for.
    LAST_YEARS = 5.0, "years", Chosen, "the inn is not shut in its first bad year";
    /// Hours of common work for a tonne that a farmer must gain before going to another market.
    CHANGES_FOR_HOURS = 1.0, "h/t", Chosen, "design page 14: not for a penny, which was about an hour's work in 1750";

    // The old country
    /// Share of good level land under the plough in an old country.
    PLOUGHED = 0.42, "share", Unchecked, "England about 1750 had a third under the plough, hills and heaths counted in";
    /// Share of ploughed land that is sown in a year; the rest lies fallow.
    SOWN = 0.67, "share", Unchecked, "one field in three lay fallow";
    /// Food from the meat and milk of an ordinary hectare of old grassland.
    GRASS_FEEDS = 0.35, "million kcal/ha", Unchecked, "from memory: a cow to a hectare and a half";
    /// Share of the people of an old country who live in its towns.
    IN_TOWNS = 0.12, "share", Unchecked, "England about 1750 without London, from memory; another tenth lived in small towns that are villages here";
    /// How much farther into empty land the farms of an old country reach every year, for a game that
    /// opens later than the calendar begins.
    FRONTIER_KM = 1.5, "km a year", Unchecked, "from memory: the farms of Pennsylvania and Virginia went inland by one to three kilometres a year between 1700 and 1770, before there was a railway";
    /// How much faster than its country a town grows: trade goes where trade is.
    LARGE_DRAWS = 1.25, "power", Chosen, "by eye, so that the first town of twenty is four or five times the usual one";
    /// People who have landed on new land.
    LANDED = 4000.0, "people", Chosen, "design page 15: some thousands at one harbour";
    /// A step lower than this parts nobody.
    LEAST_BARRIER_M = 15.0, "m", Chosen, "a slope one walks up without noticing";
    /// Share of the settlers who still live by the landing on the first day.
    BY_THE_LANDING = 0.4, "share", Chosen, "a guess; the rest have gone to their fields";
    /// From one village of an old country to the next.
    VILLAGES_APART_KM = 2.4, "km", Unchecked, "England has a parish to every ten square kilometres and two villages in many; no field is then more than half an hour away";
    /// People to one church in an old town.
    HEADS_A_CHURCH = 2600.0, "people", Unchecked, "from memory: Norwich had one to every thousand, new towns one to several thousand";
    /// Rooms on a hectare of a town of 1750.
    ROOMS_A_HA = 250.0, "rooms/ha", Unchecked, "from memory of old town plans: two or three hundred people to a hectare";
    /// What a great river parts, in metres of a hill that parts as much, for each metre of width.
    RIVER_PARTS = 1.5, "m/m", Chosen, "a river of 200 m is as hard to cross as a hill of 300";
    /// The same for the sea: more than any hill.
    SEA_PARTS = 4000.0, "m", Chosen, "design page 15: at a sea first of all";
    /// The same for a sky under which nothing grows.
    SKY_PARTS = 250.0, "m", Chosen, "design page 15 has the turn of the climate last";

    // What a place is worth beside plain farmland, as a share more
    /// A ford, or the lowest bridge.
    PULL_FORD = 0.35, "share", Chosen, "a guess; every traveller of a wide country comes by";
    /// A sheltered shore.
    PULL_HARBOUR = 0.6, "share", Chosen, "a guess; loads change hands there";
    /// The mouth of a river.
    PULL_MOUTH = 0.5, "share", Chosen, "a guess";
    /// The place where barges have to stop.
    PULL_HEAD = 0.45, "share", Chosen, "a guess";
    /// Two rivers meeting.
    PULL_MEETING = 0.3, "share", Chosen, "a guess";
    /// Ore that shows at the surface.
    PULL_ORE = 0.4, "share", Chosen, "a guess";
    /// Water that turns mills.
    PULL_MILLS = 0.25, "share", Chosen, "a guess";

    // Houses
    /// Rooms for each head on the first day.
    ROOMS_A_HEAD = 0.9, "rooms", Unchecked, "a labourer's six in one room, a farmer's four in five";
    /// How much dearer a room gets with each storey above the fewest a house is built with.
    STOREY_DEARER = 0.04, "share", Unchecked, "thicker walls below, stairs, and everything carried up";
    /// Warmth to which a room is kept while it is heated.
    WARM_C = 16.0, "°C", Unchecked, "older people's memory of British homes before central heating";
    /// Warmth that a room of a brick cottage loses for each degree.
    ROOM_LOSES = 70.0, "W/°C", Unchecked, "a cottage of three rooms about 200";
    /// Share of the hours and rooms that are heated.
    HEATED = 0.25, "share", Unchecked, "one fire in the evening";
    /// Between day and night where it rains all the year, and how much more where it never does.
    SWING_WET_C = 7.0, "°C", Unchecked, "Singapore";
    /// What a dry month adds to it.
    SWING_DRY_C = 9.0, "°C", Unchecked, "Yazd has some 16 between noon and dawn";
    /// Warmer than this by day one rests and works badly.
    HOT_DAY_C = 27.0, "°C", Unchecked, "where comfort tables put the end of comfort in still air";
    /// Warmer than this one sleeps badly.
    HOT_NIGHT_C = 24.0, "°C", Unchecked, "from memory of studies of sleep in warm nights";
    /// How much the sun on roof and walls warms a shut house.
    SUN_C = 5.0, "°C", Unchecked, "a guess for a light roof";
    /// Tonnes on a square metre that hold back half of the swing of the day.
    HOLDS_T_M2 = 1.5, "t/m2", Unchecked, "walls of half a metre of clay";
    /// Hours of rest and work lost in a room for each degree too hot over a month.
    HOT_HOURS = 6.0, "h", Chosen, "a guess: a quarter of an hour a day";
    /// Hours to fetch a gigajoule that stays in the room from the woods, where nobody sells
    /// fuel.
    FETCHED_HOURS = 20.0, "h/GJ", Unchecked, "an open fire keeps 1.8 gigajoules of a tonne of dry wood (firewood in facts/goods/wood.toml), so it takes 0.56 t, some 0.8 t green: felled, split and carried home at 24 hours a green tonne, which is from memory";
    /// What a square metre of garden is worth to those who dig it, in hours a year, their own
    /// work taken off.
    GARDEN_HOURS = 0.12, "h/m2", Unchecked, "allotment societies count some 2 kg of vegetables to a square metre, worth about a quarter of an hour in 1750, for some minutes of digging";
    /// More garden than this for each room nobody digs beside his work.
    GARDEN_M2 = 70.0, "m2", Unchecked, "an allotment of ten rods is 253 m2, for a family in three or four rooms";
    /// What people give a year for a room with something that older houses have not, such as large
    /// panes or current in the wall, in hours.
    BETTER_HOURS = 14.0, "h", Chosen, "a guess: about a quarter of what a room costs a year";
    /// Share of the houses of wood and straw that burn down in a year where they stand close.
    BURNT = 0.02, "share", Unchecked, "from memory: thatched market towns lost a good part of themselves once in two or three generations";
    /// Rent of a square metre at the edge of a town where nobody has named a price, in hours a year.
    FIELD_HOURS = 0.046, "h/m2", Unchecked, "good land about 1750 was let for a pound an acre, from memory: 185 hours of common work at cost::given::FIRST_WAGE, for 4,047 square metres; gardens near a town for several times that";
    /// What shops give for a room in the middle of a town beyond what a family does, in hours a year,
    /// for the root of its people: so many more go by on each metre of a high street.
    CUSTOM_HOURS = 0.1, "h", Chosen, "a guess, used where nothing has a price: twice a home's rent in a city of 300,000";
    /// Share of rooms that stand empty between two tenants when nothing is amiss.
    EMPTY_USUAL = 0.05, "share", Unchecked, "three weeks in a year";
    /// Weeks a landlord thinks it usual to wait for a tenant.
    WAITS_WEEKS = 5.0, "weeks", Unchecked, "the same three weeks, and finding out about them";
    /// Hours of common work asked for a room and a month where nobody ever let one and
    /// nobody can say what building one costs.
    FIRST_RENT = 20.0, "h a month", Unchecked, "a labourer of 1750 paid about a tenth of what he earned for his room";
    /// The least share of a house that its builder pays with coin of their own.
    OWN_LEAST = 0.33, "share", Unchecked, "a mortgage was two thirds of a house's worth";
    /// Share of what they can spare that people put into one row of houses.
    PUTS_IN = 0.5, "share", Chosen, "nobody lays out all they have at once";
    /// Share of a council's coin that it puts into homes when rooms are short.
    COUNCIL_PUTS = 0.1, "share", Chosen, "a guess; its streets and its poor come first";
    /// How differently people reckon the same bill, and how differently patient they are.
    DIFFER = 0.15, "spread", Chosen, "a guess: two in three within a seventh";
    /// Of that, what a whole town shares: its masons have their hand in with brick, or its carpenters
    /// with frames, and anything else is dearer there than the sum says.
    TOWNS_WAY = 0.9, "share", Chosen, "by eye: most old towns are mostly of one kind of house";
    /// And what is left to each builder in it.
    OWN_WAY = 0.4, "share", Chosen, "by eye: a few of another kind stand among them";
    /// From so many rooms on a house is put up by a company with an architect, which reckons and has no
    /// custom to keep to.
    COMPANY_ROOMS = 40.0, "rooms", Chosen, "a guess: a block for ten families or more is beyond a master mason and his savings";
    /// How differently patient people are.
    PATIENCE_DIFFERS = 0.3, "spread", Chosen, "Stella, 22 Dec 2026: patience differs from person to person; how much is a guess";
    /// Hours to take down a house, for each square metre of its floors.
    DOWN_HOURS_M2 = 3.0, "h/m2", Unchecked, "a quarter of what fitting it out took";
    /// Months of living that somebody keeps in the house before they build another.
    KEEPS_MONTHS = 3.0, "months", Chosen, "a guess: a quarter of a year";
    /// Of what lies in an owner's purse, the part they would put into new houses where their
    /// old ones stand.
    PUTS_AGAIN = 0.75, "share", Chosen, "a guess: they have the rents of the others to live on";
    /// Rooms that are being built count in full if they will be ready within so long.
    COUNTS_WITHIN = 1.0, "years", Chosen, "treaty 33: what will come within a year";
    /// Years after which a house counts as old before the law.
    OLD_YEARS = 100.0, "years", Chosen, "what most countries protect is older than living memory";

    // Houses on the farms, and those that people put up by themselves
    /// Hours to fell a tonne of wood, trim it and drag it some hundred metres.
    WINS_WOOD = 14.0, "h/t", Unchecked, "from memory: a man with an axe fells and cuts some three tonnes of green wood in four days, and an ox or his sons drag it";
    /// Hours to dig a tonne of clay or turf, or to gather one of loose stones, and to bring it to the wall.
    WINS_EARTH = 5.0, "h/t", Unchecked, "from memory: a man digs and barrows some two tonnes of clay a day over a short way; stones off a field are no quicker";
    /// Rock that comes out in pieces to lay a wall of: hours to dig a cubic metre.
    HARD_ROCK = 4.0, "h/m3", Chosen, "facts/nature/rocks.toml: what is softer than sandstone crumbles";
    /// Ground through which water runs quicker than this holds no wall together.
    EARTH_BINDS = 0.35, "share", Chosen, "facts/nature/rocks.toml, `leaks`: loess and till stand, sand and gravel do not";
    /// Wood on a piece of ground from which some cabins can be built.
    TREES_FOR_CABINS = 100.0, "m3", Chosen, "a guess: some ten cabins of eight tonnes";
    /// Of the farmhouses of an old country, the part that are large ones with six rooms or more. The others are
    /// cottages by a holding.
    LARGE_FARMHOUSES = 0.25, "share", Chosen, "so many that there are four rooms to a farmer's household of five, which is from memory";
    /// The oldest farmhouses that stand on the first day.
    FARMHOUSE_YEARS = 160.0, "years", Unchecked, "from memory: most of rural England was built anew between 1570 and 1700";
    /// Of the houses of the first day in its streets and lanes, those in which the owner lives himself, by what
    /// he lives from: work on the land for hire; work in a shop; a desk; a business; savings.
    OWN_LAND = 0.12, "share", Chosen, "from memory: Gregory King counted some 180,000 families of freeholders among 1.36 million in 1688, most of them farmers; of cottagers some had their house free or by copy, or had put it up on the waste overnight";
    OWN_SHOP = 0.15, "share", Chosen, "the same, for smiths and weavers";
    OWN_DESK = 0.25, "share", Chosen, "a guess";
    OWN_BUSINESS = 0.5, "share", Chosen, "a guess: a master lives over his shop, and half of them bought or built it";
    OWN_OLD = 0.25, "share", Chosen, "a guess: who has savings has mostly put some of them into his roof";

    /// Of the houses that are let or stand empty, those that their landlord would sell in some quarter of a year.
    SELLS_A_QUARTER = 0.05, "share", Chosen, "a guess: a house changes hands once in some ten to twenty years, when somebody dies or needs the coin";

    // Streets
    /// The shortest street anybody lays out.
    STREET_LEAST_M = 55.0, "m", Chosen, "four or five houses on each side past the corner";
    /// The longest laid out at once.
    STREET_MOST_M = 320.0, "m", Chosen, "four minutes on foot; longer ones are two streets";
    /// How far plots along the old road and the market place reach back.
    BURGAGE_M = 46.0, "m", Unchecked, "burgage plots were narrow and 40 to 100 m deep, and later filled with courts";
    /// Steeper than this a level row is not laid out.
    EVEN_SLOPE = 0.06, "ratio", Unchecked, "about what a horse and cart like";
    /// Years after which a street without houses is a path in the grass.
    GROWN_OVER = 10.0, "years", Chosen, "a guess";
    /// Houses at once that one builder puts up as a row, with one string.
    ROW_FROM = 12.0, "houses", Chosen, "a guess: six on each side";
    /// Houses at once for which a surveyor is as good as certain to be sent for.
    SURVEYED_FROM = 120.0, "houses", Chosen, "a guess: an estate";
    /// How likely that is at the most: some owners never ask one.
    SURVEYED_MOST = 0.8, "share", Chosen, "a guess";
    /// Of streets for people on wheels, those that lead nowhere.
    LEADS_NOWHERE = 0.4, "share", Chosen, "a guess: about two in five streets of an estate of the 1960s";
    /// Years in which a town is young, and lays out its streets by a plan.
    YOUNG_YEARS = 60.0, "years", Chosen, "a guess: two generations";
    /// Share of the days' journeys that go to the shops, the school and the church in the
    /// middle, wherever people work.
    TO_THE_MIDDLE = 0.33, "share", Unchecked, "travel surveys: a third to a half of journeys are for work";
    /// Part of every way that is walked, though a tram runs.
    STILL_WALKED = 0.12, "share", Unchecked, "five minutes to the stop on a way that would take forty";
    /// Times as fast as walking at which streets are laid out for wheels.
    WHEELED = 2.5, "ratio", Chosen, "faster than a tram and slower than a car";

    /// People who bridge a river for a street of their own.
    BRIDGE_PEOPLE = 5000.0, "people", Chosen, "a guess: one bridge was the pride of a county town, and smaller ones kept to their bank";
    /// From one bridge in a town to the next.
    BRIDGES_APART_M = 520.0, "m", Chosen, "a guess: six minutes on foot";
    /// Wider than this from bank to bank a river is a ferry's business.
    BRIDGE_MOST_M = 170.0, "m", Unchecked, "from memory: few old town bridges were longer; London's, of nineteen arches, had some 280 m";

    // Ground
    /// Years for which ground under a works is let.
    LEASE_YEARS = 21.0, "years", Unchecked, "leases of 21 years were usual in English mill towns; 99 for whole estates";

    // Old walls
    /// Years after which a works that stands cold is looked at as walls and nothing else.
    LEFT_COLD = 1.0, "years", Chosen, "a guess: until then its owner hopes to light it again";
    /// Of the floor of an old works, the part that goes to stairs and passages beside each flat.
    STAIRS = 0.25, "share", Unchecked, "from memory of blocks with a passage down the middle";
    /// Metres to a street to which a door can be made.
    NEXT_DOOR_M = 400.0, "m", Chosen, "a guess";
    /// Years that old walls last once people live in them and mend them.
    OLD_WALLS = 60.0, "years", Chosen, "a guess: as long as anybody reckons";
}
