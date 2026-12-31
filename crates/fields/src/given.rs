//! Everything that is given about the land and does not come out of it. Most of it is from
//! memory of farm accounts, field trials and forest tables, and is marked so.
//!
//! What a year's waiting is asked, how long people work and what the first hour was paid is
//! the same for everybody and stands in `cost::given`.

pub use cost::given::{HEAVY_T_HA, SPOILS_SOON, YOKE_DAYS, YOKE_HOURS};

base::givens! { pub GIVENS:
    // ------------------------------------------------ the sky
    /// Kilometres between the middles of two districts that have weather of their own.
    SKY_KM = 32.0, "km", Chosen, "a day's ride: one valley can fail while the next does well";
    /// How alike a month is in two districts of a region: the part of its straying, squared, that all
    /// of them have together. The harvests of two districts go together about as far.
    SKY_SHARED = 0.7, "likeness", ReadBefore, "rain gauges 50 km apart in Slovenia go together at 0.71 in summer, the season in which rain is most local (Kobal 2022). Harvests come out less alike than their sky, because no two districts lie alike: at 0.4 to 0.6, by crop and country, and any two of Saxony's hundred small districts went together at about 0.5 in 1792 to 1811 (worked out from Uebele, Gruenebaum and Kopsidis 2013). comparison/reading/weather.md, points 1 to 3";
    /// How far a month's rain strays over a whole region where 900 mm fall in a year, as a share of the
    /// usual. At one place it strays more, by what its district has of its own.
    SKY_SWING = 0.43, "share", ReadBefore, "England and Wales 1766 to 1850: a month 0.38 to 0.52, and one says next to nothing about the next (Met Office, HadEWP; comparison/reading/weather.md, point 4)";
    /// Degrees by which a month strays from the usual warmth in the warmest part of the year.
    SKY_SUMMER = 1.15, "°C", ReadBefore, "central England 1750 to 1850: 1.0 to 1.3 in summer (Met Office, HadCET; comparison/reading/weather.md)";
    /// The same in a month that is as much colder as an English winter.
    SKY_WINTER = 1.75, "°C", ReadBefore, "as above: 1.5 to 2.0 in winter";
    /// How much colder than summer an English winter is.
    SKY_COLDER = 13.0, "°C", Unchecked, "central England: about 16 degrees in July and 3 in January";
    /// The part of a month's warmth, squared, that lasts from one late autumn to the next.
    SKY_LASTS = 0.13, "share", WorkedOut, "October to July together strayed by 0.68 degrees in central England, and ten months that knew nothing of each other would by 0.46 (comparison/reading/weather.md)";
    /// How much faster the harm grows than the straying. At nought a season twice as dry would do
    /// twice the harm, and one as wet as another is dry as much good as that does harm.
    FEAR_BENDS = 0.5, "a half of the rain", Chosen, "a guess: bad years go deeper than good ones rise, but France's crop stood 12 in 100 over its trend in 17 years of 99 and 18 under it in 9 (comparison/reading/weather.md)";
    /// How far a crop strays by what rain and warmth do not explain: rust, flies, one night's frost.
    CROP_LUCK = 0.11, "share", WorkedOut, "rain and warmth by the month explain 32 to 39 in 100 of how yields swing (Ray and others 2015), and a district's wheat swung by about 0.15. comparison/reading/weather.md, point 3, says 0.10 to 0.12";
    /// The part of that luck, squared, which crops sown in the same half of the year have together.
    LUCK_OF_KIN = 0.75, "share", Chosen, "a guess: rye and wheat went together at 0.79 in Germany, 1878 to 1898, and autumn corn and spring corn only weakly in Saxony (comparison/reading/weather.md). At this they do so at about a half and a fifth";
    /// Rain that has to fall as snow to cover the ground.
    SNOW_MM = 25.0, "mm", Unchecked, "a foot of fresh snow is an inch of water";
    /// Share of a full cover that a degree above freezing melts in a day.
    SNOW_MELTS = 0.015, "a degree and day", Unchecked, "3 to 5 mm a degree and day, over a deep winter's snow";
    /// The coldest month of a place without a winter.
    NO_WINTER_C = 8.0, "°C", Chosen, "warm enough for something to grow all year";
    /// Spring has come when a month is this warm.
    SPRING_C = 8.0, "°C", Unchecked, "April in England, when barley is sown";

    // ------------------------------------------------ rivers
    /// How unevenly a month's rain falls on its weeks: the spread of its logarithm.
    STORMS = 0.6, "ratio", WorkedOut, "from memory of daily records the wettest week of a usual year brings four to five times an even share, which is a spread of 0.8 among all its weeks; a place's months stray by about half of the usual by themselves (SKY_SWING), which is 0.5 of that, and the root of 0.8 squared less 0.5 squared is left for the weeks";
    /// Of the rain on open ground in a cool month, what runs off within days.
    RUNS_OFF = 0.35, "share", Unchecked, "from memory of gauged English and German rivers, a third to a half over the year";
    /// Of what would run off in a cool month, what the sky takes back at 25 degrees; it begins at five.
    SUMMER_DRIES = 0.6, "share", Unchecked, "from memory: English rivers carry a third in August of what they carry in January, on as much rain";
    /// How much more than its mean over the year runs off in a cool month, so that the year comes out
    /// at RUNS_OFF.
    COOL_RUNS = 1.3, "ratio", WorkedOut, "one over the mean of what is left at the warmths of a mild year, five to eighteen degrees";
    /// Of melting snow, what runs off.
    MELT_RUNS = 0.8, "share", Chosen, "a guess: the ground below is frozen or full";
    /// Of that, what a wood holds back.
    WOOD_HOLDS = 0.5, "share", Unchecked, "from memory of pairs of valleys of which one was felled: the peaks rose by a third to a half";
    /// Of what a river carries in a usual year, the part that comes evenly out of the ground.
    FROM_THE_GROUND = 0.4, "share", Unchecked, "from memory: a quarter on clay, three quarters on chalk";
    /// A river answers to the rain a day later for so many kilometres of the width of its land.
    RISES_KM = 15.0, "km/day", Unchecked, "from memory: the Severn takes three or four days from the hills to Gloucester";
    /// What the bed holds, beside what comes down in the wettest month of a usual year.
    BANKS_HOLD = 1.0, "ratio", WorkedOut, "a bed is just full every year and a half to two years (Leopold), so in a usual year half to two thirds of all stretches come over their banks at all, most of them by a finger: counted with `iso-run water --given fields::given::FLOOD_FROM=0.001` it is 30 to 80 in a hundred with 1, about 64 in the mean of three planets, and 78 with 0.85";
    /// Of the height that it would rise in its bed, what is left when it can spread.
    SPREADS = 0.6, "share", Chosen, "a guess: the plain is wide and the grass is slow";
    /// Metres over the bank at which people speak of a flood.
    FLOOD_FROM = 0.15, "m", Chosen, "over the boots";
    /// Of what stands on a field under water, what is lost.
    DROWNS = 0.7, "share", Unchecked, "from memory: corn stands a day or two of it, and is laid flat by more";
    /// Of the beasts on such ground, those that are not driven off in time.
    BEASTS_DROWN = 0.05, "share", Chosen, "a guess: the water comes by day as often as by night";
    /// Plant food in the mud on a hectare that was under water, each of the three.
    SILT_KG = 12.0, "kg/ha", Unchecked, "from memory of the Nile, a tonne of mud to a hectare for each millimetre";
    /// Of the food in the barns of flooded farms, what gets wet.
    BARNS_LOW = 0.15, "share", Chosen, "a guess: a barn stands on the highest corner of the farm";
    /// How much higher the water stands below a stretch that is walled in from end to end.
    PUSHED_ON = 0.5, "share", Chosen, "design page 4: the river runs higher past the next town; how much is a guess";
    /// What is left of that one stretch further down.
    PUSHED_LEFT = 0.7, "share", Chosen, "a guess: it spreads over the next open meadows";

    /// How far the warmth of a week strays from that of its month.
    WEEKS_STRAY_C = 2.5, "°C", Unchecked, "from memory: days of an English January stray by about 3.5 degrees from its mean and hang together for four or five of them, which leaves some 2.5 for a week";
    /// A change in what a boat can load that is worth a word along the river.
    TELLS_WATER = 0.05, "share", Chosen, "a hand's breadth on the gauge";

    // ------------------------------------------------ ground
    /// Up to this slope machines do all they can do.
    LEVEL_TO = 0.05, "ratio", Chosen, "one in twenty";
    /// From this slope on they do nothing.
    STEEP_FROM = 0.25, "ratio", Unchecked, "tractors tip over sideways at about one in four";
    /// How well a tree does on rock it does not favour.
    UNLIKED = 0.75, "share", Chosen, "a guess";
    /// Nitrogen that ordinary ground gives back in a year out of the air and its own mould.
    BACK_N = 22.0, "kg/ha a year", Unchecked, "Broadbalk's unmanured strip has given 20 to 25 kg a year since 1843";
    /// Phosphorus that ordinary ground gives back in a year out of its rock.
    BACK_P = 4.2, "kg/ha a year", Unchecked, "Broadbalk, strips without phosphate";
    /// Potassium that ordinary ground gives back in a year out of its rock.
    BACK_K = 19.0, "kg/ha a year", Unchecked, "Broadbalk, strips without potash; clay gives more and sand less";
    /// Share of the nitrogen in reach of roots that is washed out or lost to the air in a year.
    LOST_N = 0.25, "a year", Unchecked, "a quarter to a half in wet years";
    /// The part of dung's nitrogen that comes free within the year.
    DUNG_QUICK = 0.33, "share", WorkedOut, "with the two below it follows the barley of Hoosfield at Rothamsted, dunged from 1852 to 1871 and never again, for thirty years (A. D. Hall 1905, table XXXII; comparison/reading/herds.md, \"Dung is a savings bank\"). `iso-run harvests --dung` lays them side by side";
    /// The part of what dung has left in a field that comes free in a year.
    MOULD_FREES = 0.04, "a year", WorkedOut, "as above: 4 to 6 in 100 fit about equally well";
    /// The part of what dung and mould set free that is washed out, or gone into the air, before a root
    /// has it. What lies in reach goes on losing a quarter a year (`LOST_N`).
    FREED_LOST = 0.57, "share", WorkedOut, "mangels dunged every year at Rothamsted took back 32 in 100 of its nitrogen (A. D. Hall 1905, table XLII). Of what comes in reach crops take three quarters, and 0.43 of that is 0.32";
    /// Share of the phosphorus in reach that is locked up in a year.
    LOST_P = 0.06, "a year", Unchecked, "it hardly moves, but turns into what roots cannot use";
    /// Share of the potassium in reach that is lost in a year.
    LOST_K = 0.1, "a year", Unchecked, "between the other two";
    /// Share of what lies in reach that one crop can take up.
    ROOTS_REACH = 0.7, "share", Unchecked, "textbook uptake of 50 to 80 in a hundred";
    /// A crop with all the food it can use, beside the same on good ground in 1750.
    FED = 2.4, "times", Unchecked, "Rothamsted: long-strawed wheat gave 0.9 t unfed and over 2.5 t with everything";
    /// How full wild ground is, beside what comes in and is lost being even.
    FIRST_FOOD = 0.9, "share", Chosen, "new land bears well for some years and then less";
    /// The same for ground that has borne corn for centuries.
    OLD_FIELDS = 0.55, "share", Chosen, "only where the search sets out: what old fields hold follows from what they bear and what is brought to them";
    /// Nitrogen that wild clover brings into a meadow.
    GRASS_FIXES = 28.0, "kg/ha a year", Unchecked, "old meadows, 20 to 50";
    /// What the sourest ground loses of its harvest.
    SOUR_COSTS = 0.45, "share", Unchecked, "barley fails on sour land, rye and oats much less";
    /// Years in which lime or marl wears off.
    SOURS_YEARS = 20.0, "years", ReadBefore, "four farmers say 14, 14 to 20, about 20 and 25 (A. Young, The Farmer's Tour through the East of England, 1771, vol. 2, pp. 1, 17, 30, 155)";
    /// Quicklime that sweetens a sour hectare.
    LIME_T = 4.0, "t/ha", Unchecked, "two to five tons an acre in farm books of 1800";
    /// Hours to dig, cart and spread marl for a hectare from a pit near by.
    MARL_HOURS = 400.0, "h/ha", ReadBefore, "340 to 560: 60 to 100 loads an acre, 25 shillings for 120 of them to fill and spread, at a farm labourer's 11 pence for ten hours (Young 1771, vol. 2, pp. 21, 40, 154; R. C. Allen 2005, table 11)";
    /// Hours to cart out and spread a tonne of anything.
    SPREAD_HOURS = 2.5, "h/t", Unchecked, "filling, leading and shaking out dung";
    /// Nitrogen in a tonne of farmyard dung.
    DUNG_N = 6.0, "kg/t", ReadBefore, "6.4 and 6.9 at Rothamsted (comparison/reading/herds.md)";
    /// Phosphorus in a tonne of farmyard dung.
    DUNG_P = 1.3, "kg/t", ReadBefore, "Rothamsted 2019, table 3 (comparison/reading/herds.md)";
    /// Potassium in a tonne of farmyard dung.
    DUNG_K = 8.0, "kg/t", ReadBefore, "10 at Rothamsted, from modern bullocks; the page takes 6 to 10 (comparison/reading/herds.md)";
    /// Share of the dung of a herd that comes onto the fields with its goodness in it.
    DUNG_KEPT = 0.6, "share", Unchecked, "the rest is lost in the heap and on the road";
    /// Seed of which no more than this goes on a hectare is had of a pedlar, if the farm has none.
    SEEDSMAN_T = 0.04, "t/ha", Chosen, "a guess: a sack for a hectare or two is carried on somebody's back from the next country. Clover, turnips, maize; not corn or potatoes";
    /// Days before a field is sown at which whoever has no seed for it looks round for some.
    SEED_SOUGHT_DAYS = 60.0, "days", Chosen, "a guess: two months of market days";
    /// Months of hunger after which a family eats its seed.
    SEED_EATEN_MONTHS = 1.0, "months", Chosen, "a guess: what is next year's bread is touched last, but before anybody starves beside it";
    /// The part of the fields without seed at which a town talks of it.
    SEED_TOLD = 0.25, "share", Chosen, "a guess: a field in four";
    /// Of a week's food, so much of the seed they eat in a week.
    SEED_EATEN = 0.33, "share", Chosen, "a guess: about what somebody lacks who is hungry and not yet starving";
    /// What is given back for lent seed, beside what was lent.
    SEED_LENT = 0.25, "share", Chosen, "a guess: a peck on the bushel at the threshing, for half a year or more and the risk";
    /// Nitrogen in a tonne of fertiliser.
    FERT_N = 80.0, "kg/t", Chosen, "the facts give 200 kg of plant food a tonne for all of it; shared out evenly";
    /// Phosphorus in a tonne of fertiliser.
    FERT_P = 40.0, "kg/t", Chosen, "as above";
    /// Potassium in a tonne of fertiliser.
    FERT_K = 80.0, "kg/t", Chosen, "as above";
    /// Kilograms of plant food a farmer adds or leaves off when he weighs how much to spread.
    DOSE_KG = 15.0, "kg/ha", Chosen, "a sack or so";
    /// How wet drained ground is, 0 dry to 1 marsh.
    DRAINED_WET = 0.45, "share", Chosen, "moist";
    /// How wet watered ground is.
    WATERED_WET = 0.6, "share", Chosen, "wet enough for rice, not too wet for corn";
    /// How high the top of a river's bank stands over its water in a usual month.
    BANK_OVER_M = 0.8, "m", Chosen, "a guess: a cow can drink, and a wet month does not flood";
    /// Metres that wet ground has to lie over the water beside it for a ditch to run into it.
    FALLS_AWAY_M = 1.0, "m", Chosen, "a ditch as deep as a spade is long, and a hand's breadth of fall";
    /// How far farmers lead water, and how much longer the ditch is than the line across.
    LEADS_KM = 5.0, "km", Chosen, "a guess: a day's walk along it and back to see that it holds";
    LEADS_ROUND = 1.2, "ratio", Chosen, "it follows the slope";
    /// Hours a year to clear the ditches of a hectare.
    SCOURS_HOURS = 8.0, "h/ha a year", WorkedOut, "120 hours of digging that last fifteen years (facts/builds/ground.toml, field_ditch)";
    /// Hours with a farm's own pump by hand that it is worth to mind the pump house of a fen, for each hectare.
    LIFTS_HOURS = 45.0, "h/ha a year", WorkedOut, "three thousand cubic metres that fall and seep in, lifted by a metre and a half: 450 hours by hand, for a man lifts 5 cubic metres an hour by two metres (facts/living/herds.toml, water_pump). A pump house does ten times as much for each man in it as a farm's engine does: eighty horse power and two or three men for 2,500 hectares (facts/builds/ground.toml, fen_pumps)";
    /// Hours a year of the miller who lives in a drainage mill, for a hectare that it keeps dry.
    MILL_MINDS_HOURS = 13.0, "h/ha a year", WorkedOut, "one man all the year to some 150 hectares (facts/builds/ground.toml, fen_windmill)";
    /// What lies beside the field that is dug, clay, stone and wood, as hours beside the digging.
    GOT_BESIDE = 0.3, "share", Chosen, "a guess";
    /// What those who dug an old country asked for waiting, a year.
    OLD_PATIENCE = 0.05, "a year", Unchecked, "from memory: land was bought at twenty years' rent and more";
    /// What a hectare of usual grass leaves beside one of corn, and dry tonnes on it.
    GRASS_BESIDE = 0.6, "share", Unchecked, "from memory: pasture was let for somewhat less than arable in most of England about 1750";
    GRASS_USUAL = 3.0, "t/ha", Unchecked, "what an unfed English pasture bears in a year";
    /// Water led to a hectare in the dry months.
    WATER_L_S_HA = 0.7, "l/s a ha", Unchecked, "0.5 to 1 in ditches without lining";
    /// Slope that a crop feels on a terrace, beside the hill's.
    STEPPED_SLOPE = 0.25, "share", Chosen, "a step is nearly level; getting to it is not";

    // ------------------------------------------------ crops and their year
    /// Days in which ground is ploughed and sown for one crop.
    SOW_DAYS = 40.0, "days", Unchecked, "Michaelmas to the first hard frost, or March to mid April";
    /// Days before its sowing from which ground for a crop is opened, where it lies free. Without it half
    /// a year's ploughing falls into the weeks of sowing, and whoever has no team sows a third of his land.
    OPENS_AHEAD = 120.0, "days", Unchecked, "ground for spring corn was broken from Martinmas on and lay over winter in the frost, that for wheat was ploughed through the summer: English husbandry, from memory";
    /// Days in which a crop is brought in if there are hands enough.
    REAP_DAYS = 18.0, "days", Unchecked, "three weeks of August";
    /// Share of a ripe crop that is shed or spoiled in a day of usual weather.
    SHEDS = 0.008, "a day", Unchecked, "wheat left a month loses about a fifth";
    /// Days over which the flails go.
    THRESH_DAYS = 130.0, "days", Unchecked, "November to March";
    /// Days from the end of the reaping until as much new corn is threshed and carted as a
    /// town eats.
    FIRST_FLOUR_DAYS = 14.0, "days", Unchecked, "the first flails go in September for seed and for the mill";
    /// What a crop loses that is not hoed or watered at all, though it should be.
    WEEDS_COST = 0.35, "share", Unchecked, "trials without weeding lose a fifth to a half";
    /// How much less a crop bears for being on the same ground again, for the whole of it.
    SAME_AGAIN = 0.35, "share", Unchecked, "corn after corn falls by about a third from weeds and foot rot";
    /// How much worse the last hectare of a tract is than the first, for any one use.
    GROUND_SPREAD = 0.3, "share", Chosen, "wet corners, thin knolls, far ends";
    /// Years after which a field is free for something else.
    COURSE_YEARS = 4.0, "years", Unchecked, "three-field and four-course farming";
    /// Share of corn land that has to rest, if nothing else cleans it.
    REST_SHARE = 0.33, "share", Unchecked, "design page 5: a third of the ploughland lies fallow";
    /// Hours of hoeing from which on a crop leaves the ground clean.
    CLEANS_FROM_H = 130.0, "h/ha", Chosen, "potatoes and turnips do, corn does not";
    /// Hand hours for ploughing a fallow against its weeds.
    FALLOW_HOURS = 200.0, "h/ha", Unchecked, "two or three stirrings, lighter than for seed";
    /// Years in which corn that is never given a rest fills its field with weeds, or a field that rests
    /// is clean again.
    FOULS_YEARS = 3.0, "years", Chosen, "a guess: Broadbalk at Rothamsted sank within a few years of 1914, when hands for the weeds were short, and recovered once parts of it lay fallow (comparison/reading/herds.md)";

    // ------------------------------------------------ grass and beasts
    /// Dry grass that grows on a good hectare on its best day.
    GRASS_BEST = 0.034, "t/ha a day", Unchecked, "gives four to five tonnes a year in England, unfed";
    /// Share of the standing grass that lies out of reach under a full cover of snow.
    SNOW_BURIES = 0.8, "share", Unchecked, "sheep and horses scrape some of it free, cattle hardly any";
    /// Dry grass that the food in a good hectare is enough for in a year, if nobody spreads any.
    GRASS_GROUND_FEEDS = 6.0, "t/ha a year", Unchecked, "clover and the air bring in 50 to 60 kg of nitrogen and the beasts leave most of what they eat on the ground; a tonne of grass holds 15 to 20 kg. Natural pastures in warm wet countries give 4 to 8";
    /// Below this share of its best grass counts as not growing.
    GRASS_STOPS = 0.1, "share", Chosen, "a week's growth would not fill a sheep";
    /// Share of the year's grass that beasts really eat.
    GRASS_EATEN = 0.6, "share", Unchecked, "the rest is trodden down or left";
    /// Dry grass at which a sward grows no further.
    GRASS_FULL = 3.0, "t/ha", Unchecked, "knee high";
    /// Share of standing grass that wilts in a day.
    GRASS_WILTS = 0.004, "a day", Unchecked, "leaves live some weeks";
    /// Share of the standing grass that beasts can bite off in a day.
    GRASS_BITE = 0.06, "a day", Unchecked, "";
    /// Grass shorter than this is being worn out.
    TURF_WORN = 0.25, "t/ha", Unchecked, "two or three centimetres";
    /// Share of the damage to turf that heals in a day.
    TURF_HEALS = 0.0012, "a day", Unchecked, "two or three years for worn ground";
    /// What a growing beast eats beside a grown one.
    YOUNG_EAT = 0.5, "share", Unchecked, "the same as `matter` reckons with";
    /// Share of the young that live to be grown.
    YOUNG_LIVE = 0.85, "share", Unchecked, "";
    /// Years a beast lives for each it needs to grow up.
    LIVES_TIMES = 1.6, "times", Unchecked, "a cow of three is sold off at six or seven";
    /// Years added to that.
    LIVES_YEARS = 1.5, "years", Unchecked, "the small ones live longer for their size";
    /// Share of a herd that dies in a day when it gets nothing at all, for each share it lacks.
    STARVES = 0.01, "a day", Unchecked, "half of them in ten weeks";
    /// Hours to kill and cut up a tonne of living beast.
    KILL_HOURS = 27.0, "h/t", WorkedOut, "the yard recipes in food.toml, by live weight";
    /// Share of what beasts want in the months without growth that they find outside all the same.
    FOGGAGE = 0.35, "share", Unchecked, "grass that stood in autumn is grazed until about Christmas, and sheep scrape for it under a little snow";
    /// Share of the straw that can be fed. The rest is bedding, thatch and chaff in the wind.
    STRAW_SPARED = 0.5, "share", Unchecked, "";
    /// Share of its coin that a family puts into beasts when it goes out to live behind a herd.
    STAKES_ON_BEASTS = 0.6, "share", Chosen, "the rest is flour and powder for the first winter";
    /// Living beasts that somebody who comes by sea to stay has with him, of each kind that is lacking where he lands.
    LANDS_WITH = 0.02, "t a head", Chosen, "a guess: a ship with a hundred and fifty people lands seven horses, or some sixty sheep";
    /// What a beast to breed from costs beside one for the butcher.
    HEIFERS_COST = 1.4, "ratio", Chosen, "a heifer in calf is two beasts";
    /// What a herd that is only beginning feeds, beside one as large as its grass.
    HERD_GROWS_FOR = 0.4, "share", Chosen, "a herd doubles in four or five years";
    /// Of the hours that a beast in milk takes, those at the pail.
    MILKING = 0.7, "share", Unchecked, "from memory of English dairies: two milkings of ten minutes a day are 120 hours of a cow's 170 (facts/living/herds.toml)";
    /// Hours to rear a beast for a year, beside those a grown one takes.
    REAR_HOURS = 0.25, "share", Unchecked, "young stock run on the rough grass and are fed once a day in winter";
    /// Feed that falls off a hectare of ploughland for pigs and hens.
    SCRAPS_T = 0.05, "t/ha", Unchecked, "gleanings, whey, peelings, acorns";
    /// How far apart the costs of pigs and hens lie from yard to yard, on either side of the middle one.
    SHEDS_DIFFER = 0.15, "share", Chosen, "a guess: by so much some farmers feed a pig for less than others";
    /// How much a yard of pigs or hens grows in a year when it earns as much as it costs.
    SHED_PACE = 0.25, "a year", Chosen, "sheds have to be built and sows kept back";
    /// How many times as many beasts are bought when they cost half: at 1 people spend the same on them.
    BEASTS_BEND = 1.0, "ratio", Chosen, "a guess between bread and cloth: whoever has no horse ploughs with oxen or goes on foot";
    /// Months within which a farmer has to have the beasts that he lacks: those that he can have by then he counts on ([`crate::teams`]).
    UNTIL_HE_PLOUGHS = 6.0, "months", Chosen, "half a year: from the ploughing of autumn to that of spring";
    /// When so large a part of the beasts at a market finds a buyer, as many are driven there next week.
    MOST_GO = 0.8, "share", Chosen, "a guess: some always go home again";
    /// The part of the beasts that are parted with which goes to market on its feet, however few are bought there.
    A_FEW_GO = 0.05, "share", Chosen, "a guess: or nobody would ever hear that somebody buys them again";
    /// Grass beside hay of the same weight dry: nobody mows it, but what is eaten there is not made into hay.
    GRASS_IS_HAY = 0.3, "share", Chosen, "a guess: mowing, turning and leading in are most of what hay costs";
    /// Between which prices beside what a beast is worth in the herd some farmers sell it and others keep it, as a logarithm.
    BREEDERS_DIFFER = 0.4, "ratio", Chosen, "a guess: half as dear again, and all but a few sell; a third cheaper, and hardly anybody does";
    /// Days in which beasts go to the butcher that eat more than they bring.
    KILLED_OFF_DAYS = 60.0, "days", Chosen, "a guess: a village kills its pigs over a winter and not in a week";
    /// Weeks of corn that lie threshed for the beasts while there is more in the ricks.
    THRESHED_WEEKS = 2.0, "weeks", Chosen, "a fortnight's bin";
    /// How much worse one kind of beast does on all the grass than on a little of it.
    SAME_BEASTS = 0.12, "share", Unchecked, "sheep and cattle together use a pasture better";
    /// Dry tonnes that the beasts eat on a hectare in a year from which on it is fenced.
    FENCED_FROM_T = 1.5, "t/ha", Unchecked, "half of what an English pasture gives; the ranges of the American plains, at a beast to ten hectares and more, stood open until wire was cheap";
    /// Hours a year for the fences and gates of a hectare of pasture.
    FENCE_HOURS = 6.0, "h/ha", Unchecked, "";

    // ------------------------------------------------ woods, water and the wild
    /// Hours to fell, trim and drag out a cubic metre by axe and horse.
    FELL_HOURS = 3.0, "h/m3", Unchecked, "wood.toml has two and a half to four";
    /// Hours to cut and stack a tonne of firewood from small trees.
    CORD_HOURS = 5.5, "h/t", ReadBefore, "a cord of 1,814 kg in a day of ten hours (B. Devereaux, Iron, How Did They Make It, part II, 2020, after D. Sim and I. Ridge, Iron for the Eagles, 2002)";
    /// Firewood in the branches of a cubic metre of stem.
    BRANCHES_T = 0.15, "t/m3", Unchecked, "";
    /// Bark that is worth stripping from it.
    BARK_T = 0.02, "t/m3", Unchecked, "only some of the trees are oak or spruce";
    /// Hours to dig a hectare over for an orchard, beyond a year's ordinary ploughing. What wild
    /// ground takes stands in `cost`.
    BREAK_HOURS = 150.0, "h/ha", Unchecked, "stones and roots, spade deep";
    /// Hours to hedge and ditch a hectare that was common.
    HEDGE_HOURS = 90.0, "h/ha", Unchecked, "";
    /// Hours to plant a hectare with trees and keep them until they stand.
    PLANT_HOURS = 100.0, "h/ha", Unchecked, "";
    /// What the owner of an estate asks for a year's waiting for his woods.
    ESTATE_WAITS = 0.04, "a year", Read, "design page 11: from 1750 to 1900 safe loans in Britain paid three to five";
    /// What whoever holds a wood has of the timber that others fell there, beside the pay for felling and carting it.
    STUMPAGE = 0.5, "share", Chosen, "a guess: half of what is left over";
    /// Share of a young stand that is taken out in a year so that the rest has light.
    THINNED = 0.012, "a year", Unchecked, "a stand loses some two fifths of all it ever grows to thinnings, from yield tables as remembered";
    /// Hours a year of a forester for each hectare that he keeps.
    FORESTER_HOURS = 2.0, "h/ha", Unchecked, "one man to about a thousand hectares, and planters in spring";
    /// The smallest wood that is worth a forester's way.
    FOREST_HA = 30.0, "ha", Chosen, "";
    /// Years in which trees come back on ground that is left alone.
    SCRUB_YEARS = 18.0, "years", Unchecked, "Broadbalk Wilderness was a thicket after twenty";
    /// How quickly wild animals fill the room they have.
    WILD_GROWS = 0.35, "a year", Unchecked, "deer; small ones are quicker and bears slower";
    /// Game in a square kilometre of wild country.
    GAME_T_KM2 = 0.5, "t/km2", Unchecked, "five or six deer and what goes with them";
    /// Hours of hunting for a tonne of meat where nobody has hunted before.
    GAME_HOURS = 900.0, "h/t", Chosen, "a deer in about four days with the carrying";
    /// Hides that come with a tonne of game.
    GAME_HIDES = 0.08, "t/t", Unchecked, "";
    /// Fish that a square kilometre of sea can hold.
    FISH_SEA_T = 48.0, "t/km2", ReadBefore, "the North Sea gave 3.5 million tonnes in 1995 from 570,000 km2 (Wikipedia, North Sea), 6.1 a year on each. Taken as the most it can give, which is a quarter of what it holds times FISH_GROWS: 4 x 6.1 / 0.51";
    /// Fish that a square kilometre of lake can hold.
    FISH_LAKE_T = 4.0, "t/km2", Unchecked, "";
    /// A river as wide as this is worth a boat and a net.
    FISH_RIVER_M = 40.0, "m", Chosen, "";
    /// How quickly fish fill the water.
    FISH_GROWS = 0.51, "a year", ReadBefore, "Atlantic cod, 0.34 to 0.76 (FishBase). It gives most at half of what the water holds";
    /// How far a boat goes out for a day.
    BOATS_KM = 30.0, "km", Unchecked, "out before dawn and back for the market";

    // ------------------------------------------------ work and the road
    /// Working days for which one field keeps one team busy at the plough.
    FIELD_DAYS = 15.0, "days", Chosen, "gives two hectares to a pair of oxen, about the five acres of an enclosed field of 1760";
    /// Years in which a farm's hedges come to stand where its machines want them.
    FIELD_YEARS = 15.0, "years", Unchecked, "English hedges went in the thirty years after the tractor came";
    /// How much longer the way is than the crow flies.
    CROW_BENDS = 1.3, "times", Unchecked, "";
    /// Kilometres a loaded cart makes in a day.
    CART_KM_DAY = 25.0, "km", Unchecked, "";
    /// Living weight that one drover walks to market.
    DROVE_T = 12.0, "t", Unchecked, "thirty cattle, or three hundred sheep";
    /// Share of its worth that a beast loses in a day on the road.
    WALK_THINS = 0.006, "a day", Unchecked, "a tenth in a fortnight or so";
    /// Share of the heat of a fire that a farm's engine turns into work.
    STEAM_USES = 0.05, "share", Unchecked, "a portable engine of 1870";
    /// Days that a tract's farmer stays with a market at the least.
    MARKET_KEPT_DAYS = 700.0, "days", Chosen, "he knows the people there";
    /// Days after most of the bread has come in before anybody thinks about where to sell: the first evening on which a town may, and as many more until the last.
    AFTER_HARVEST_DAYS = 30.0, "days", Chosen, "a guess: threshing has begun, and at Michaelmas or Martinmas rents are due and leases end";
    /// How much better another market has to be.
    MARKET_WORTH = 0.08, "share", Chosen, "design page 14: a farmer does not change market for a penny";

    // ------------------------------------------------ coin
    /// How far farmers differ in what they ask for a year's waiting, by ratio.
    PATIENCE_SPREAD = 0.25, "ratio", Chosen, "Stella, 22 Dec 2026: patience differs from person to person";
    /// How far their ways of reckoning a price differ.
    HABIT_SPREAD = 0.3, "ratio", Chosen, "a guess";
    /// Days that a stock should last of what comes in all the year round.
    STOCK_DAYS = 35.0, "days", Chosen, "";
    /// Share of the purse that goes to one purchase at the most.
    SPEND_SHARE = 0.12, "share", Chosen, "";
    /// Working days of wages that must lie in the purse for each hand that is hired.
    PAID_AHEAD_DAYS = 40.0, "days", Chosen, "";
    /// The part of the corn in the barn, beyond the beasts' own, that a farm would give for wages.
    CORN_IN_WAGES = 0.5, "share", Chosen, "a guess: the rest is for the rent and the smith";
    /// The most of a wage that is paid in corn.
    MOST_IN_CORN = 0.8, "share", Chosen, "a guess: nobody can wear corn";
    /// How readily a yard does without hands when they get dearer. At 1 it would spend the
    /// same on fewer.
    PUTS_OFF = 3.0, "ratio", Chosen, "a guess: a half dearer, and it takes less than a third of them; as merchants do";
    /// Days for which hands are hired for a season's work.
    SEASON_JOB_DAYS = 35.0, "days", Unchecked, "a month of harvest and the days about it";
    /// Weeks of outlay that stay in the purse.
    KEEP_WEEKS = 6.0, "weeks", ReadBefore, "Arthur Young, Farmers Guide (1770), vol. II: 60 pounds of cash in hand beside 477 a year for rent, rates and labour. They sell all year round, and it is no gap from one harvest to the next";
    /// With less than this part of that in their purse the farms look round for coin: they borrow on their corn, and sell some of it for what it brings.
    SHORT_OF_COIN = 0.35, "share", Chosen, "a guess: some five weeks";
    /// Share of what is over that is shared out each month.
    SHARED_A_MONTH = 0.3, "share", Chosen, "a harvest is then spent over most of a year";
    /// Years for which farmland is let.
    LEASE_YEARS = 9.0, "years", Unchecked, "from memory: English farms were let for seven, fourteen or twenty-one years, and many from year to year";
    /// Days before the end of a lease from which on the ground is offered.
    LET_AHEAD_DAYS = 120.0, "days", Chosen, "a winter: whoever is to plough in spring has to know";
    /// Share of the old country's farmland that belongs to landlords.
    LET_SHARE = 0.65, "share", Unchecked, "England about 1750: two thirds to three quarters was let";
    /// Years of rent that the first field was sold for.
    LAND_YEARS = 22.0, "years", Unchecked, "English land sold for twenty to thirty years' purchase; from the first sale on the market says it";
    /// Years that people look back on when they say what a field leaves its owner.
    LAND_REMEMBERS = 3.0, "years", Chosen, "as long as prices are remembered (`market`): one bad harvest makes no field worthless, and three in a row make it cheap";
    /// How much more or less a seller asks after a month in which all of it went, or none.
    LAND_MOVES = 0.12, "share", Chosen, "a guess: land prices move slowly";
    /// Share of what somebody has that he puts up for sale at once.
    SELLS_AT_ONCE = 0.06, "share", Chosen, "a field and not the farm";
    /// A landlord with less than so many months of his income in his purse sells.
    SELLS_BELOW_MONTHS = 1.5, "months", Chosen, "he has to come to the next quarter day";
    /// Hectares that a full farmyard serves.
    BARN_HA = 40.0, "ha", WorkedOut, "what the `farmyard` of facts/goods/food.toml is written for. The mean farm of England and Wales had 44.7 in 1851 (the census of that year, population tables II, p. lxxxi)";
    /// Years in which a farmyard wears out.
    BARN_YEARS = 55.0, "years", WorkedOut, "the mean of its walls, roof and floors in food.toml";
    /// A harvest below this share of a usual one is told of.
    HARVEST_POOR = 0.82, "share", ReadBefore, "France's wheat fell further than this below its trend in 9 years of 99, Britain's by estimate in 5 of 40 (comparison/reading/weather.md, point 5)";
    /// And one above this.
    HARVEST_GOOD = 1.12, "share", ReadBefore, "France's stood further above it in 17 years of 99 (the same)";

    // ------------------------------------------------ ground of one's own
    /// What it costs to watch and to house hired hands, beside their wage. Nobody watches his
    /// own family.
    WATCHES = 0.125, "share", Chosen, "a guess: a bailiff or a foreman to some eight hands";
    /// How much more each hour of a team or a machine costs somebody who has work for it on a few
    /// days only.
    SMALL_DEARER = 0.5, "share", Chosen, "a guess: the way there, the waiting, and what the owner asks";
    /// How many more hours a small farm takes for the same field: strips far apart, a short day at
    /// each, nobody who does one thing all week.
    SMALL_HOURS = 0.5, "share", Read, "wages for an acre on Young's farms of about 1770, by Allen 1988: 1.50 pounds below 20 ha, 0.96 at 60 to 80 ha, and what a farm bears did not follow its size (comparison/reading/holdings.md)";
    /// How far farmers differ in what they could pay for the same ground, beside what the work on
    /// it costs.
    FARMERS_DIFFER = 0.15, "share", Chosen, "a guess";
    /// The part of a tract's leases that run out in a year.
    LEASES_END = 0.17, "a year", Chosen, "a guess: from a third in open country, let from year to year, to a tenth on great estates";
    /// The part of an open common that is grazed by the beasts of families.
    COMMON_TO_ALL = 0.9, "share", Chosen, "a guess: farms had rights there too";
    /// The part of a common that is waste and open to everybody's beasts. On the rest each holding
    /// has a right to so many and no more.
    WASTE = 0.2, "share", Read, "3.8 of the 19.5 parts in a hundred of England's land that had any common right, 1725 to 1774 (comparison/reading/holdings.md)";
    /// What those who live from hire on the land hold on the first day beside those who have a farm.
    SOME_GROUND = 0.15, "ratio", Read, "20 in a hundred have some ground and too little, 45 a garden or nothing: about a third of them with half of what is enough (the same page)";
    /// Ground behind the house of a smith or weaver in a village, for each head.
    GARDEN_HA = 0.05, "ha", Chosen, "a guess: half an acre to a cottage of four or five";
    /// Hectares below which nobody goes out to clear wild ground.
    A_CLAIM_HA = 2.0, "ha", Chosen, "a guess: what two people can break in a winter or two";
    /// People to a household of those who go to new land.
    A_HOUSEHOLD = 4.6, "people", Unchecked, "from memory: two parents and between two and three children, as in the lists of ships to Pennsylvania and to Albany in 1820";
    /// Kilometres to the market at which wild ground is worth about a third of the same next to it.
    HEARD_OF_KM = 40.0, "km", Chosen, "a guess: two days there and back";
    /// Days over which it shows how well somebody keeps his ground.
    CARE_DAYS = 120.0, "days", Chosen, "a guess: a season";
    /// The part of its ground that a family lets go in a week that did nothing of what it asked for.
    LETS_GO = 0.02, "a week", Chosen, "a guess: half of it within a year";
    /// Hectares of its own for which a family that cannot work them goes to the notary and lets them.
    A_STRIP_HA = 0.2, "ha", Chosen, "half an acre: for less nobody writes a lease";
    /// The part of its beasts that a family sells in a week which has gone hungry for a month.
    SOLD_IN_NEED = 0.25, "a week", Chosen, "a guess: one of four, and next week another";
    /// The part of threshed corn that families keep back for their beasts until they have enough, when the house has its bread.
    TAIL_CORN = 0.3, "share", Chosen, "a guess: the small grain and a little more";
    /// The part of its coin that a household of means puts into ground in a month when some is for
    /// sale.
    INTO_GROUND = 0.2, "share", Chosen, "a guess: ground was what everybody with coin wanted";
    /// Of food that has gone bad, the part that a pig can still eat.
    TO_THE_TROUGH = 0.9, "share", Chosen, "a guess: a pig eats a rotten apple and a sour pail, and not what is mouldy through";
    /// What spoils quicker than this is carried home on the day, the rest once a week.
    CARRIED_SOON = 0.05, "a day", Chosen, "milk, and nothing that keeps for a fortnight";
    /// The chance of a place for hire that farm people of the old country reckon with on the first
    /// day. The plan could say it, and was asked on 24 December 2026: while it has work for hardly half of
    /// the hands an hour of a family's own is worth so little that families would hold every field, the
    /// great farm is gone and half of the country has neither ground nor hire. So it stays a guess until
    /// the plan has work for most.
    FIRST_PLACE = 0.7, "share", Chosen, "a guess: labourers of 1759 found some 64 in a hundred of their work on farms, which Allen assumes (comparison/reading/holdings.md), and a little elsewhere";

    // ------------------------------------------------ the first day
    /// What a team leaves of the ploughing that is counted by hand, with its keep.
    TEAM_LEAVES = 0.3, "share", WorkedOut, "the ox team in herds.toml";
    /// The most of a tract that is under the plough on the first day.
    PLOUGH_MOST = 0.75, "share", Chosen, "lanes, yards, banks and commons have the rest";
    /// Under this part of a usual harvest nobody of the old country counts on a crop.
    HARDLY_BEARS = 0.33, "share", Chosen, "a guess: twice the seed and a little over";
    /// Of what beasts eat in winter that is no corn, the part that is straw.
    STRAW_FED = 0.5, "share", Unchecked, "from memory: before roots were fed a beast wintered on straw and got hay when it worked or gave milk";
    /// Hectares of ploughland for each plough and team.
    HA_A_PLOUGH = 22.0, "ha", Unchecked, "";
    /// How far boats, and ponds, of one harbour differ in what they bring for the same work.
    YARDS_DIFFER = 0.25, "share", Chosen, "a guess: the best skippers of a harbour land twice what the poorest do";
    /// Fish landed for each person of a town by the water.
    FISH_A_HEAD = 0.006, "t a year", Unchecked, "";
    /// For so long the farms' purse can pay their hands on the first day.
    FIRST_COIN = 0.5, "years", Chosen, "a guess: what a farm pays its hands from one sale of corn to the next, and with it the rent of a quarter";

    // ------------------------------------------------ who has something new first
    /// Farms that keep a machine between them, or have it from whoever goes with one from farm to
    /// farm, where none has enough work for it alone.
    SHARE_ONE = 4.0, "farms", Chosen, "a guess. In Germany a third of the farms of two to five hectares had their corn threshed by a machine in 1907 (comparison/reading/ideas.md), and none of them owned one";
    /// What it costs to lay a farm out for another course of crops, in years of all that its land costs.
    NEW_ROTATION = 1.0, "years", Chosen, "a guess: the hedges, the marl and the beasts to eat the turnips. A gain of a fifth is then taken up at 0.06 a year; turnips and clover went through Norfolk at 0.03 to 0.09 (our sums from Campbell and Overton 1993, in comparison/reading/ideas.md)";
    /// The usual farm of each size: under twenty hectares, up to a hundred, and more.
    USUAL_SMALL = 10.0, "ha", Chosen, "a guess: what a family works with its own hands and a neighbour's team";
    USUAL_MIDDLING = 45.0, "ha", Chosen, "a guess: the middle by ratio of 20 and 100";
    USUAL_LARGE = 150.0, "ha", Chosen, "a guess; the large farms of the south Midlands had 60 hectares and more (Allen 1992, in comparison/reading/holdings.md)";
    /// Of what a crop lives by, the part that comes back into the ground by itself.
    BY_ITSELF = 0.2, "share", Chosen, "a guess, for a farmer who weighs a new way of tending the ground; what really comes back is worked out in `soil`";
    /// Days for which a farm has spades and scythes lying in its shed, and what a pair of hands takes along to new land.
    SHED_DAYS = 90.0, "days", Chosen, "a season: the smith is seen to before the ploughing, the hay and the harvest";
    BROUGHT = 0.010, "tonnes a hand", Unchecked, "from memory of what settlers were told to bring: two axes, a spade, a hoe or two, a scythe, a saw, an auger and wedges";
    /// What stands in a farmer's ricks and byres, in years of the pay for the work on his farm.
    RICKS = 0.5, "years", Chosen, "a guess, for how heavily the price of a machine weighs with him";
    /// Of the land that families do not work for themselves, the part in farms of less than a hundred
    /// hectares.
    LAND_MIDDLING = 0.5, "share", Unchecked, "in the south Midlands early in the eighteenth century 22 in 100 of the open land lay in farms of 60 to 100 acres and 54 in larger ones (Allen 1992, table 4-4, in comparison/reading/holdings.md); how much of that was over 100 hectares is a guess";
}
