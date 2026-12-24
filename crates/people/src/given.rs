//! What is given about people and does not come out: how long a body lives, what an hour of
//! rest is worth, how far ahead a family looks. What they do with it comes out.
//!
//! What others have to know as well stands once, in `cost`: how patient people are
//! (`cost::WAITING`), how long they work in a year
//! (`cost::year`), and what the first of them were paid (`cost::given::FIRST_WAGE`).
//!
//! Nothing here has been fitted to a run. A number marked `Chosen` is a guess that says so.

base::givens! { pub GIVENS:
    // How people differ
    /// How much patience and habits differ from one group to another, as a spread of ratios.
    DIFFER_PATIENCE = 0.3, "ratio", Chosen, "Stella, 22 Dec 2026: patience differs from person to person; how much is a guess";

    // Days of their own
    /// Days between two times that a group works out what a coin is worth to it.
    RECKONS_DAYS = 30.0, "days", Chosen, "a household looks at its purse about once a month";
    /// Days between two counts of a group's people.
    COUNTS_DAYS = 56.0, "days", Chosen, "short beside the years over which ages and families change";
    /// Days between two looks at other towns.
    LOOKS_ROUND_DAYS = 182.0, "days", Chosen, "a guess: twice a year";
    /// Days between two times that a group thinks about schools, trades and what it leaves.
    THINKS_DAYS = 365.0, "days", Chosen, "design page 2: large decisions about once a year";
    /// Grown people below which a group moves in with the next.
    FEW = 9.0, "people", Chosen, "half a dozen homes; smaller groups cost as much to reckon and say nothing";
    /// The same among those who live from a firm or an estate: three such homes are worth telling apart.
    FEW_OWNERS = 3.0, "people", Chosen, "a guess: two homes";

    // The purse
    /// Pounds in the purse beside a year's income that a group likes to have at hand.
    PURSE_YEARS = 0.115, "years", Chosen, "six weeks, a guess";
    /// Years of income a group with plenty would like to have put by when it is sixty.
    SAVES_YEARS = 3.0, "years", Chosen, "a guess; what it can spare decides how much of it comes about";
    /// Years of income that a group keeps within reach before it puts coin into anything of somebody else's.
    CUSHION_YEARS = 0.5, "years", Chosen, "a guess: a winter without work";
    /// The part of what it has beyond that which a group puts into one venture that earns without end.
    INTO_ONE = 0.3, "share", Chosen, "a guess: one bad mill should ruin nobody";
    /// How often a family that has something over goes to the attorney with it.
    LENDS_OFTEN = 6.0, "times a year", Chosen, "a guess: when rents and harvests have come in, and now and then in between";
    /// What people ask a year for coin that they put into farmland, beside what they ask of a venture.
    GROUND_ASKS = 0.45, "ratio", Unchecked, "English land sold for twenty to thirty years' rent while a trader asked ten in a hundred: design page 11, what ten in a hundred does to things that last";
    /// Years over which a purse that is too full or too thin is brought back to what it should be.
    CATCH_UP_YEARS = 1.5, "years", Chosen, "a guess: quick enough to matter, slow enough not to swing";
    /// How much of the way to a new worth of a coin a group goes each time it reckons.
    LEARNS_WORTH = 0.5, "share", Chosen, "a guess: habits of spending change over some months";
    /// Weeks over which income is felt as income.
    INCOME_WEEKS = 13.0, "weeks", Chosen, "a guess: a quarter of a year";
    /// Weeks of bread and rent kept back before anything else is bought.
    KEEPS_BACK_WEEKS = 2.0, "weeks", Chosen, "wages come by the week and rent by the month";
    /// The part of what they have in hand that families give in a week to their own who are in need.
    KIN_GIVE = 0.02, "share", Chosen, "a guess: a purse of six weeks then gives a tenth of its income";
    /// Bare livings that somebody has to have before kin are helped.
    KIN_FROM = 1.3, "ratio", Chosen, "a guess: whoever has just enough gives nothing away";
    /// The age from which people live on what they have put by.
    RESTS_FROM = 62.0, "years", Chosen, "a guess: when strength goes; many worked until they dropped";
    /// The age to which people make their savings last.
    LIVES_TILL = 82.0, "years", Chosen, "a guess: somewhat longer than most who reach sixty live";

    // Going to market
    /// Errands of a household in a week, for everything together. What takes a small part of the purse is bought seldom and more at a time.
    TRIPS = 10.0, "a week", Chosen, "a guess; it also keeps the bids of thirty thousand groups countable";
    /// Goods half spoiled within so many days are eaten when they are bought.
    FRESH_DAYS = 10.0, "days", Chosen, "a week and a little over";
    /// Weeks of food and fuel in the house, of what keeps.
    LARDER_WEEKS = 3.0, "weeks", Chosen, "a guess";
    /// Weeks more that are laid in when it is cheap, by those who can.
    HOARD_WEEKS = 20.0, "weeks", Chosen, "a guess: from one harvest to the next spring";
    /// Spoiling in a week at which only half as much is kept.
    SPOILS_A_WEEK = 0.02, "share", Chosen, "a guess";
    /// Days after which one in three still asks for a good that is no longer to be had.
    FORGETS_DAYS = 60.0, "days", Chosen, "a guess: a season";
    /// Years over which those who would like to own something come round to buying it.
    COMES_ROUND_YEARS = 2.0, "years", Chosen, "a guess: households replace and add a few things a year";
    /// How much stronger a finished thing pulls when it is new in a town.
    NEW_LIKING = 0.5, "ratio", Chosen, "design page 9: a small liking, on trial";
    /// Years for which a thing is new in a town.
    NEW_YEARS = 8.0, "years", Chosen, "a guess";
    /// Years in which about two in three of those who can afford it have a pipe or a wire led in.
    JOINS_YEARS = 8.0, "years", Chosen, "from memory: British homes with electric light went from a third to two thirds within ten years about 1930";
    /// Years in which homes give up a pipe or a wire that brings nothing.
    UNJOINS_YEARS = 3.0, "years", Chosen, "a guess";

    /// Of the food in a house that the river came into, what is spoiled.
    LARDER_WET = 0.6, "share", Chosen, "a guess: the flour on the floor, and not the ham in the chimney";

    // Rooms
    /// Hours of common work that a room for a year costs where nobody has ever let one.
    FIRST_ROOM_HOURS = 200.0, "hours", Unchecked, "the reckoning at the head of facts/people/wants.toml: a room in 1750";
    /// Years for which families agree on their rooms, on the middle.
    LEASE_YEARS = 2.0, "years", Chosen, "a guess, between a week in a mill town and three lives on an estate";
    /// How much longer or shorter than that one agreement is than another.
    LEASES_DIFFER = 0.5, "share", Chosen, "a guess; if all were alike, a town would look for rooms in one month of every second year";
    /// Days before an agreement runs out that a family looks for the next.
    LOOKS_AHEAD_DAYS = 30.0, "days", Chosen, "a month's notice";
    /// The part of its income that a family will not go beyond for rent.
    RENT_AT_MOST = 0.5, "share", Chosen, "a guess; the worth of a coin nearly always decides sooner";

    // Work
    /// What an hour of rest is worth where people work the year of 1750, in the units of worth of
    /// facts/people/wants.toml.
    REST = 0.012, "worth", WorkedOut, "a third of what an hour's pay is worth to a labourer of 1750 by the reckoning at the head of wants.toml (0.036)";
    /// How much more a further hour of rest is worth as the year of work grows longer.
    REST_BENDS = 5.0, "power", WorkedOut, "by the same reckoning an hour's pay was worth 0.0197 in 1904, when people worked 2,650 hours, 0.0049 in 1950 (2,050) and 0.0018 in 2002 (1,600; comparison/reading/spending.md): each tenth off the year goes with some two fifths off that";
    /// Weeks over which somebody who finds work feels that he has no rest, and the other way round.
    RESTS_WEEKS = 6.0, "weeks", Chosen, "a guess";
    /// How many times the worth of an hour's rest an hour's pay has to be worth before anybody goes to work for it: the way there, and the tired evening.
    TOIL = 1.7, "ratio", WorkedOut, "the mean of 1904, 1950 and 2002 in the same reckoning (1.7, 1.5 and 1.9). In 1750 it was 3: custom, and not the wish of those who worked, kept the days few";
    /// Years over which the custom of a town follows what people there would like.
    CUSTOM_YEARS = 20.0, "years", Chosen, "a guess: Voth has Saint Monday gone in the fifty years after 1750, others find it in Birmingham a century later";
    /// Years over which a day grows shorter once those who work may agree among themselves.
    AGREES_YEARS = 45.0, "years", Unchecked, "from memory: ten and a half hours before 1824, nine from 1872, eight by 1919";
    /// The length of day that tires least for what is done in it, the way there and back counted.
    SHORT_DAY = 7.8, "hours", Unchecked, "from memory: where the day has stood since the 1930s, while the year went on growing shorter by Saturdays and holidays";
    /// The longest day that anybody keeps at all the year.
    LONGEST_DAY = 12.0, "hours", Unchecked, "from memory of the first mills, meals left out";
    /// Years for which a coin waits that is put by for rest: what an hour is worth then is counted at the patience of today.
    LATER = 20.0, "years", Chosen, "a guess: from the middle of a working life to the end of it";
    /// How much less an hour of a woman does than a man's in work that asks for nothing but strength.
    WEAKER = 0.25, "share", Chosen, "a guess: for day work of the 1750s that asked for no skill women had 0.60 of a man's pay (J. Humphries and J. Weisdorf 2015, table A1, read). How much of that was strength and how much closed doors is disputed (comparison/reading/spending.md); half of each is taken, at the labourer's strength of 0.8";
    /// How much less women are paid than the same hands would bring, for the places that are left to them, while trades and agreements are closed.
    KEPT_DOWN = 0.25, "share", Chosen, "the other half of the same 0.60. Girls of the mills of 1833 earned what boys did until about sixteen, and women of thirty 0.43 of a man (the same page)";
    /// What somebody does who has only begun to learn a trade, beside one who knows it.
    LEARNER = 0.35, "share", Chosen, "a guess: learners were fed and paid little";
    /// Years of work over which half of those in a trade and more leave it.
    WORKING_LIFE = 28.0, "years", Chosen, "a guess at the mean time that somebody stays in a trade";
    /// Weeks without work in which two in three have come down to what they would take at worst.
    HOLDS_WEEKS = 20.0, "weeks", Chosen, "a guess; design page 10 leaves open how readily a wage falls";
    /// How far under the going wage somebody goes who has long been without work.
    GIVES_WAY = 0.5, "share", Chosen, "a guess; what the hours are worth at home or in other work holds it sooner";
    /// How much over the going wage the members of a union ask while all of them have work.
    UNION_ASKS = 0.03, "share", Chosen, "a guess";
    /// How much less than others somebody bears to be paid, or to earn at a bench, before they change.
    BEARS = 0.15, "share", Chosen, "a guess: changing has a cost";
    /// How soon somebody leaves who is paid less than that.
    LEAVES_JOB = 0.25, "a week", Chosen, "a guess: within a month or so of having seen it";
    /// The part of their hours for hire that people take home in a week when the bench there brings far more.
    GOES_HOME = 0.1, "a week", Chosen, "a guess: a few at a time; if all went at once the wage would saw";
    /// What they would take in other work, beside the pay there, before they ask less in their own.
    OTHER_WORK = 0.9, "share", Chosen, "a guess: a trade is worth holding on to";
    /// Years of school from which a trade counts as office work or a profession.
    OFFICE_SCHOOL = 3.0, "years", Chosen, "design page 9: office work, teaching, nursing or a profession";
    /// A trade learnt in no more than this is open to anybody.
    QUICK_YEARS = 0.5, "years", Chosen, "design page 9: weeks, and half a year on the land";

    // The house
    /// As much housework as a home of ordinary size has a use for in a day, in hours by hand: beyond it nothing is cleaner.
    HOUSE_ENOUGH = 13.0, "hours a day", WorkedOut, "with the two below it, from three readings: 5 hours a home about 1750, 7.5 about 1900 with a tap and a range, 7 in 2005 when machines did three sevenths of it (comparison/reading/spending.md, point 4)";
    /// How soon it is enough, as in facts/people/wants.toml.
    HOUSE_SATES = 0.8, "power", WorkedOut, "the same";
    /// What it weighs beside the wants there.
    HOUSE_WEIGHT = 0.245, "worth", WorkedOut, "the same, with an hour of hers worth 1.8 times REST in 1750, 0.8 in 1904 and 0.12 in 2002";
    /// What an hour of hers is worth on the first day, in hours of rest.
    HOUR_AT_FIRST = 1.8, "ratio", WorkedOut, "an hour's pay is worth three hours of rest to a labourer of 1750, and hers was 0.6 of that";
    /// Hours a day that a home of 1900 gave to what things and services have taken over since.
    HOUSE_BY_HAND = 7.5, "hours a day", Read, "54 hours a week of a man and a woman together in 1900 (Ramey and Francis 2009, table 4, in the same page); goods/house.toml says of each machine what it saves in such a home";
    /// Rooms of a home that takes so much. One with more takes more by its rooms, to those who live
    /// in it or to their servants.
    HOUSE_ROOMS = 3.0, "rooms", Unchecked, "two grown people and a child or two, at nine rooms to ten people as `towns` lays them out";
    /// The same for each child under six.
    CHILD_HOURS = 1.0, "hours", Chosen, "a guess: more for the first and less for the fourth";
    /// The least that keeps a home going: fire, water and porridge.
    HOUSE_LEAST = 2.2, "hours a day", Chosen, "a guess: less than half of what a home of 1750 gave";
    /// The part of a child's strength that the house has of it while it is at school.
    PUPILS_HELP = 0.2, "share", Chosen, "a guess: before and after school";
    /// How much more than half of it falls to women who are not paid for any work.
    HOUSE_CUSTOM = 0.45, "share", WorkedOut, "0.93 of it was theirs in 1900 and 0.64 in 2005 (the same page), when they worked for pay a twentieth and some seven tenths of what men did";
    /// Units of a good table that a year of the best kept house adds for each grown person.
    HOT_DINNERS = 0.2, "units a year", Chosen, "a guess: as much as twenty kilograms of meat, for a stew instead of cold bread";
    /// How well a house was kept in 1750, by the same measure.
    KEPT_THEN = 0.38, "share", WorkedOut, "5 hours of the 13";
    /// The part of what a crowded street does that stays outside the best kept house, beside one of 1750.
    CLEAN_SAVES = 0.5, "share", Chosen, "a guess: hands and linen washed, milk kept covered, no lice; part of why children died less from 1900 on where nothing else had changed";
    /// Hours that a unit of home things gives back when it is a machine, a service or a pipe.
    HOURS_BACK = 3.0, "hours", Chosen, "facts/goods/house.toml counts about half of the hours a machine saves, at some 0.6 hours a unit; a guess at what that means for a home that did it all by hand";
    /// The part of the hours a wife could hire out that stays at home when her pay is her husband's.
    WIFE_STAYS = 0.35, "share", Chosen, "a guess";

    // Servants
    /// Rooms of a house for each servant that it has work for.
    ROOMS_A_SERVANT = 1.5, "rooms", Chosen, "design page 9: a landowner's twelve rooms and eight servants";
    /// The part of its income that a household gives for servants who live in: wages, and their board
    /// at the family's table, which is paid here with the wage.
    SERVANTS_COST = 0.21, "share", Unchecked, "wages of 7 in 100 of an income of 150 to 700 pounds, 1888 to 1905 (comparison/reading/spending.md, checked), and twice as much again for their keep, from memory";
    /// Of the day of one servant, so much has to be wanted and paid for before a household takes on any.
    TAKES_ON = 0.5, "share", Chosen, "a guess: two houses may share a girl";

    // At one's own bench
    /// What an hour at home is reckoned at beside a labourer's hour for hire.
    HOME_HOUR = 0.6, "ratio", Chosen, "a guess: hours between meals, in one's own house";
    /// Weeks between two looks at other work for the bench.
    BENCH_WEEKS = 13.0, "weeks", Chosen, "a guess: a few times a year";
    /// How often somebody who looks for work for the bench tries a thing nobody here sells.
    TRIES = 0.06, "share", Chosen, "a guess: some town tries most things within a few years";
    /// The part of the spare hours that goes into a first lot.
    FIRST_LOT = 0.25, "share", Chosen, "a guess: nobody makes a year's stock of what may not sell";

    // Free land
    /// Standing timber on a hectare that is woods from side to side.
    THICK_WOOD = 200.0, "m3/ha", Unchecked, "a grown natural wood has 200 to 400";
    /// What such ground bears beside the fields of the same tract, which were taken first.
    LEFT_OVER = 0.7, "share", Chosen, "a guess: the best ground goes first";
    /// How much likelier a child is born where free land offers it a place.
    LAND_CALLS = 0.25, "share", Chosen, "a guess; design page 14: people marry younger while there is free land";

    // Ground of one's own
    /// Weeks of idle hands after which a family looks for ground to clear.
    LOOKS_FOR_GROUND = 6.0, "weeks", Chosen, "a guess: it is no light thing to go";
    /// Years for which somebody has to have food who goes out to clear ground.
    FED_UNTIL = 0.5, "years", Read, "first returns came after 6 to 18 months (comparison/reading/holdings.md); the shorter, since they go while they can still get back";
    /// Days from the first ripe field until there is new flour in the house.
    NEW_CORN_DAYS = 30.0, "days", Unchecked, "three weeks of reaping, and the first sheaves threshed for the mill";
    /// So many times what it will eat until the next harvest a family keeps.
    KEEPS_BY = 1.1, "ratio", Chosen, "a guess: the next harvest may be late";
    /// What a family eats that has enough of its own in the barn, beside the least.
    EATS_ITS_FILL = 1.3, "ratio", Chosen, "a guess: some 2,700 kilocalories a day, about what farm people of the time are said to have eaten";
    /// Weeks over which it takes to market what is over.
    SELLS_WEEKS = 8.0, "weeks", Chosen, "a guess: a cartload now and then through the winter";
    /// The most of a day's food that people care to have of one thing that will not keep.
    OF_ONE_THING = 0.4, "share", Chosen, "a guess: milk in the porridge and a bowl beside it";

    // Learning
    /// The age at which a child takes up a trade, unless school keeps it longer.
    TAKES_UP_AT = 14.0, "years", Unchecked, "the usual age of apprentices, from memory";
    /// The age at which school begins.
    SCHOOL_FROM = 6.0, "years", Unchecked, "from memory";
    /// The age from which somebody has to teach a child who went to a high school himself.
    HIGH_FROM = 12.0, "years", Unchecked, "from memory: the usual end of the first school, in most countries and centuries";
    /// How many times as long a learned trade takes beside a master as at a university.
    BY_A_MASTER = 2.0, "ratio", Chosen, "a guess: surgeons were bound for seven years where a doctor of medicine studied for three or four";
    /// How much more the town where somebody has studied, or grew up, draws him than any other where he would live as well.
    KNOWS_PEOPLE = 0.25, "share", Chosen, "a guess: friends, teachers, a first customer";
    /// Months of school in a year.
    SCHOOL_MONTHS = 10.0, "months", Unchecked, "from memory";
    /// The age from which hardly anybody begins a trade that takes more than two years.
    TOO_OLD = 32.0, "years", Chosen, "a guess: a family cannot live on a learner's pay";
    /// How much of a trade a child has seen at home before it takes it up.
    WATCHED = 0.4, "share", Chosen, "a guess";
    /// Of the time that somebody with too little school spends beside a clerk, a surgeon or a teacher
    /// to learn the trade, so much goes into letters and sums, and counts as school.
    LETTERS_BESIDE = 0.5, "share", Unchecked, "from memory: articled clerks and surgeons' apprentices of the 18th century served five to seven years and came with little more than reading";
    /// How quickly a trade is learnt where there is no work of the kind.
    WITHOUT_WORK = 0.2, "share", Chosen, "a guess: from a father who used to do it";
    /// The part of a year for pay that a wife works, over a life with children in it.
    HER_YEAR = 0.3, "share", Read, "English budgets of 1750 to 1850: 35 in 100 wives in steady work, 25 now and then (Horrell, Humphries and Weisdorf 2022, in comparison/reading/spending.md, point 7)";
    /// What the grown know of a trade that is learnt in weeks when they have just taken it up.
    NEW_HAND = 0.6, "share", Chosen, "a guess";
    /// The same of a trade that takes longer.
    NEW_LEARNER = 0.1, "share", Chosen, "a guess";
    /// The age from which people begin to stop working for want of strength. Hardly anybody of eighty works.
    TIRES_FROM = 54.0, "years", Chosen, "a guess";
    /// The part of their own years at school that parents see to for their children, whatever it brings.
    AS_PARENTS = 0.9, "share", Chosen, "a guess; design page 9: seldom less than the parents had";
    /// Bare livings that the old must have from what they own and have saved before they rest as they like.
    RESTS_ON = 1.5, "ratio", Chosen, "a guess: somewhat above the least";
    /// How many rest all the same, for want of strength, beside those who can afford to.
    RESTS_ANYHOW = 0.15, "share", Chosen, "a guess";
    /// How many stop working when a pension is theirs.
    PENSIONED = 0.8, "share", Unchecked, "from memory of Britain after 1950";
    /// How much better than its trade a family must live on what it owns before it stops working.
    LIVES_WELL = 1.5, "ratio", Chosen, "a guess";
    /// Years of school that a year with parents who can read is worth.
    HOME_TEACHES = 0.15, "share", Chosen, "a guess";
    /// The same in a town with books enough to lend, beside what such parents teach.
    LIBRARY_TEACHES = 0.1, "share", Chosen, "a guess: two thirds of what the parents do";
    /// How much sooner a trade is learnt where whoever learns it can read about it in a library.
    LIBRARY_HELPS = 0.1, "share", Chosen, "a guess; the mechanics' libraries of the 1820s were founded for this";
    /// What a town gives for nothing, in evenings out a year for each grown person: a park large
    /// enough for all, seats in church, and books to borrow.
    PARK_EVENINGS = 9.0, "evenings a year", Chosen, "a guess: a walk every other Sunday, worth a third of an evening out";
    CHURCH_EVENINGS = 10.0, "evenings a year", Unchecked, "from memory: the count of 1851 found four in ten there on a Sunday; at half an evening each that is ten a year";
    LIBRARY_EVENINGS = 5.0, "evenings a year", Chosen, "a guess: one reader in ten, a book a week";
    /// How much more a trade is worth to a child who grew up beside it.
    FOLLOWS = 0.35, "share", Chosen, "a guess: half learnt, tools in the house, known to whoever hires";
    /// What a trade is worth to somebody whom its members would rather not admit.
    KEPT_OUT = 0.6, "share", Chosen, "a guess, until the law lets anybody learn";
    /// The part of the women in a closed trade's households who work at it all the same.
    LET_IN = 0.1, "share", Chosen, "a guess: widows and daughters of masters";
    /// How sharply people choose: at 6, a trade worth a tenth less is taken half as often.
    CHOOSES = 6.0, "ratio", Chosen, "a guess: people differ in what they like and what they know";
    /// The part of what it can spare that a family gives for school.
    SCHOOL_SHARE = 0.35, "share", Chosen, "a guess";
    /// The part of a skill lost in a year by somebody who does not use it.
    SKILL_FADES = 0.08, "a year", Chosen, "a guess";
    /// The part of the grown who change trade in a year when another is far better.
    CHANGES = 0.25, "a year", Chosen, "a guess for people of twenty-five";
    /// How much better another trade must be before anybody grown takes it up.
    CHANGE_COSTS = 0.25, "share", Chosen, "a guess: what one knows and whom one knows";

    // Being born and dying
    /// Likelihood of dying in a year at birth, in the best conditions of 1750, over that at any age.
    YOUNG_DIE = 0.13, "a year", Unchecked, "from memory of English parish registers: a sixth or more died in their first year, in the usual conditions";
    /// Years in which that falls to about a third.
    YOUNG_FADES = 1.7, "years", Unchecked, "the same: most of those who died young died before they were five";
    /// How much sooner hunger kills the smallest than the grown.
    WEAK = 2.0, "ratio", Chosen, "a guess";
    /// Newborn who die within a week, in the best conditions of 1750.
    NEWBORN_DIE = 0.045, "share", Unchecked, "from memory";
    /// Likelihood of dying in a year at any age.
    GROWN_DIE = 0.0058, "a year", Unchecked, "from memory: about eight in a thousand at twenty-five in the usual conditions of 1750";
    /// Likelihood of dying in a year of age, at sixty, in the best conditions of 1750.
    OLD_DIE = 0.021, "a year", Unchecked, "from memory of English life tables";
    /// How that grows with each year of age.
    OLD_GROWS = 0.088, "a year", Unchecked, "Gompertz: it doubles in about eight years, in every country and century";
    /// Food at which more does no more good, beside the least a body can live on, for somebody whose table is as good as a labourer's of 1750 ([`GOOD_TABLE`]).
    WELL_FED = 1.45, "ratio", Read, "2,977 kilocalories a day, the best fed national mean that was opened, over the 2,050 of the least (Harris, Floud and Hong 2015, appendix 1, in comparison/numbers/world.csv). It was 1.7 while meat counted for half as much again as it fills";
    /// How much likelier people die who have no more than the least.
    THIN = 0.6, "share", Chosen, "a guess: sickness finds the thin";
    /// How fast people die with nothing at all to eat. It grows by the power one and a half of what they lack.
    HUNGER_KILLS = 3.0, "a year", Chosen, "a guess: at half of the least about two in three die within a year";
    /// Food beside the least under which people are said to go hungry. One who is a hair under it
    /// may live to be old, and is nobody's hungry man.
    HUNGRY_UNDER = 0.93, "share", Unchecked, "from memory: hunger is reported where people have under 1,900 kilocalories a day for long; the least of wants.toml is 2,050";
    /// The share of a day's work that a body can do on the least that keeps it alive.
    TIRED = 0.7, "share", Unchecked, "from memory of R. W. Fogel: of the poorest fifth in England about 1790 most had the strength for a few hours of light work a day";
    /// Food beside the least from which nobody is tired for want of it.
    RESTED = 1.25, "ratio", Unchecked, "some 2,400 kilocalories a day, near what labouring families of 1750 had, whose hours are those that the recipes tell";
    /// Units of good food a year at which somebody is as well fed as his bread says. With none of it he
    /// is worse off, with much better.
    GOOD_TABLE = 0.4, "units a year", Chosen, "a guess: what a labourer of 1750 has, some 20 kg of meat with milk and cheese";
    /// How much better he can be fed by it as sickness sees it.
    TABLE_HELPS = 0.2, "share", Chosen, "a guess: meat and milk against rickets, wasting and the fevers that find the thin";
    /// Weeks over which a body forgets what it ate.
    BODY_WEEKS = 8.0, "weeks", Chosen, "a guess: two months of fat";
    /// How much likelier the young and the old die without any fire.
    COLD_KILLS = 0.3, "share", Chosen, "a guess";
    /// How much likelier people die in a crowded town with foul water, beside open country.
    CROWDING_KILLS = 1.1, "share", Chosen, "a guess: in 1850 the large English towns lost twice as many children as the shires";
    /// People to a square kilometre of built ground at which half of that is felt.
    CROWDED = 12000.0, "people a km2", Unchecked, "from memory: a market town had some 10,000, the worst quarters 100,000";
    /// How much of that somebody meets who works on the land.
    COUNTRY_MEETS = 0.15, "share", Chosen, "a guess: on market days";
    /// What several to a room do beside what a crowded street does.
    ROOM_CROWDS = 0.5, "share", Chosen, "a guess: the lodging house beside the alley";
    /// How much of the dangers of thin food and of crowding the grown feel beside children.
    GROWN_FEEL = 0.45, "share", Chosen, "a guess: they bear both better";
    /// How much of the danger of crowding the old feel, most of whose sicknesses are their own.
    OLD_FEEL = 0.3, "share", Chosen, "a guess";
    /// The part of it that clean water in every house takes away.
    WATER_SAVES = 0.5, "share", Chosen, "a guess: what goes by the pump is the larger half of it";
    /// The part that drains under every street take away.
    DRAINS_SAVES = 0.3, "share", Chosen, "a guess";
    /// How much of that good comes of water that nobody filters.
    UNFILTERED = 0.4, "share", Chosen, "a guess: a main from up the river brings less than the pump beside the privy, and London had cholera from it all the same";
    /// The part of all deaths that a nurse and a doctor at hand prevent, beside what ideas do.
    CARE_SAVES = 0.25, "share", Chosen, "a guess; what medicine knows stands with the ideas";
    /// Hours of care a year for each person at which half of that is reached.
    CARE_HOURS = 12.0, "hours", Chosen, "a guess";
    /// Hours of a doctor or a nurse a year for each person, at home or on a ward, at which nobody is turned away who could be saved by what they know.
    HEALED_BY_HOURS = 6.0, "hours", Chosen, "from memory: about 2000 each person spent on the mean one day of the year in a hospital bed, with some six hours of nursing, and saw a doctor five times";
    /// Years over which care that was had still counts.
    CARE_LASTS = 0.5, "years", Chosen, "a guess: a leg that was set stays set, and next winter's cough is another";
    /// How many of those who would die of a fever are saved by what cures it.
    CURED = 0.8, "share", Unchecked, "from memory: one in three died of pneumonia before penicillin, one in twenty after";
    /// Boys among the newborn.
    BOYS = 0.512, "share", Unchecked, "from memory: 105 boys to 100 girls";
    /// Children a couple would like to see grow up, if they cost nothing and life were as it was.
    CHILDREN_WISHED = 4.2, "children", Chosen, "a guess at human nature; what each costs takes most of it away";
    /// What a child may cost of a couple's income before the wish falls to about a third.
    CHILD_WEIGHS = 0.42, "share", Chosen, "a guess";
    /// What a child has of the living of a grown person in its home.
    CHILD_LIVES = 0.6, "share", Chosen, "a guess: smaller plates, older clothes";
    /// The part of a room that it takes beside what one of the wants counts for a child.
    CHILD_ROOM = 0.5, "share", Chosen, "a guess: children share beds";
    /// The part of a childhood in which it holds its mother from work for pay.
    CHILD_HOLDS = 0.4, "share", Chosen, "a guess: the first eight years of twenty";
    /// What it is paid beside a grown labourer, over the years in which it works for its parents.
    CHILD_EARNS = 0.45, "share", Chosen, "a guess: little at ten and nearly all at eighteen";
    /// How much fewer children people have where nobody finds work.
    IDLE_WEIGHS = 0.5, "share", Chosen, "a guess";
    /// How many more they have where every tenth room stands empty.
    ROOMS_CALL = 0.2, "share", Chosen, "a guess";
    /// Food beside the least at which hardly a child is conceived.
    BARREN = 0.55, "ratio", Unchecked, "from memory of the Dutch winter of 1944: at half of the least, births fell by half and more";
    /// Food beside the least from which as many are as ever.
    FERTILE = 1.15, "ratio", Chosen, "a guess: a little over the least";
    /// Children a woman bears who begins young and never stops.
    CHILDREN_AT_MOST = 9.0, "children", Unchecked, "from memory: the Hutterites had about nine";
    /// How much the wish follows from living better or worse than as a child.
    HOPE_BENDS = 0.5, "power", Chosen, "Stella, 19 Dec 2026: births follow the feeling of opportunity; how strongly is a guess";
    /// Years over which parents come to see that children live.
    GENERATION = 25.0, "years", Chosen, "design page 9: a generation";
    /// The part of the children that parents of 1750 expect to live.
    LIVED_BEFORE = 0.62, "share", Unchecked, "from memory of English parish registers";
    /// The part of a man's pay on which a young woman reckons when she leaves to marry.
    MARRIES_ON = 0.8, "share", Chosen, "a guess: most lived on two people's work";
    /// How readily a child leaves home whose pay would just feed and house it.
    LEAVES_HOME = 0.45, "a year", Chosen, "a guess";
    /// What somebody alone wants to live on, beside the least.
    PLAIN_LIVING = 1.3, "ratio", Chosen, "a guess";
    /// The part of its share of the family's coin that a child takes along.
    DOWRY = 0.5, "share", Chosen, "a guess";

    // Fevers
    /// Fevers that begin in a year among ten thousand people who live crowded with foul water.
    FEVERS = 0.12, "a year", Chosen, "a guess: one in a generation in a market town, by itself";
    /// How likely a fever is to reach a town next door in a week.
    FEVER_TRAVELS = 0.35, "a week", Chosen, "a guess";
    /// How much likelier people die while the worst of it lasts.
    FEVER_KILLS = 2.5, "share", Chosen, "a guess: a bad year then has half as many deaths again";
    /// The part of a town that goes hungry before it is told as news.
    HUNGER_TOLD = 0.08, "share", Chosen, "a guess";

    // Moving
    /// What a man reckons to earn in a strange town at what anybody can do, beside its pay, where his trade has no place.
    STRANGE_WORK = 0.9, "share", Chosen, "a guess";
    /// The part of a year for pay that a couple reckons for her when it thinks of moving.
    HER_PART = 0.4, "share", Chosen, "a guess: a child or two";
    /// Grown people's worth of food, fuel and clothes in such a home.
    HOME_EATS = 3.0, "people", Chosen, "a guess: two grown and a child or two";
    /// Rooms of such a home.
    HOME_ROOMS = 1.5, "rooms", Chosen, "a guess";
    /// How far people err about a town they have only heard of.
    HEARSAY = 0.1, "share", Chosen, "a guess";
    /// Hours on the road at which a town is heard of half as often as one next door.
    HEARD_HOURS = 6.0, "hours", Chosen, "a guess: a day on foot";
    /// Years over which those who pack spread what the move costs.
    PACKS_YEARS = 8.0, "years", Chosen, "a guess";
    /// How many still come where no room stands empty.
    NO_ROOMS = 0.25, "share", Chosen, "a guess: they lodge with kin";
    /// The part of a town's rooms that stand empty at which nobody is held back.
    ROOMS_ENOUGH = 0.05, "share", Chosen, "a guess: one in twenty";
    /// How strongly news of a fever keeps people from a town.
    SHUNS_FEVER = 3.0, "ratio", Chosen, "a guess";
    /// How strongly news of hunger does.
    SHUNS_HUNGER = 5.0, "ratio", Chosen, "a guess";
    /// How readily owners leave the place of what they own, beside others.
    OWNERS_LEAVE = 0.2, "share", Chosen, "a guess";
    /// How readily the old leave the place they live in, beside others.
    OLD_LEAVE = 0.3, "share", Chosen, "a guess";
    /// How readily those past forty-five go, beside the young.
    LATE_LEAVE = 0.12, "share", Chosen, "a guess";
    /// The part of the living abroad under which the hungry take ship.
    HOPELESS = 0.6, "share", Chosen, "a guess";
    /// The part of the young who go in a year to a town they know where they would live twice as well.
    MOVES = 0.22, "a year", Chosen, "a guess";
    /// How readily people go where they know nobody, beside where many of theirs live.
    STRANGER = 0.35, "share", Chosen, "a guess";
    /// People from home in a town at which it is half as good as home.
    KIN_ENOUGH = 40.0, "people", Chosen, "a guess";
    /// Weeks of living that it takes to settle in a new place.
    SETTLING_WEEKS = 10.0, "weeks", Chosen, "a guess";
    /// Bare livings of 1750 that people have in the country beyond the sea in that year.
    SEA_LIFE = 1.6, "ratio", Chosen, "a guess at a labourer's family in Europe";
    /// How that grows by the year.
    SEA_GROWS = 0.007, "a year", Unchecked, "from memory: real wages in Europe rose some eightfold in three hundred years; the world outside goes its own way";
    /// Settlers a year that a port draws where nobody has gone before.
    SEA_FEW = 150.0, "people a year", Chosen, "a guess: a ship";
    /// Settlers a year for each who came before.
    SEA_KIN = 0.04, "a year", Chosen, "a guess: kin follow";
    /// Years for which news of hunger keeps settlers away.
    NEWS_YEARS = 3.0, "years", Chosen, "design page 9: some years";
    /// Months of a plain living that settlers bring in coin.
    SETTLER_MONTHS = 4.0, "months", Chosen, "a guess; goods they may not bring";

    /// The part of the settlers from beyond the sea who are grown.
    SETTLERS_GROWN = 0.75, "share", Chosen, "a guess: young couples with a child";
    /// How well settlers know the work they come for.
    SETTLERS_KNOW = 0.7, "share", Chosen, "a guess";

    // The first day
    /// Pounds of coin a head in the purses of households.
    FIRST_COIN = 1.1, "pounds", Chosen, "a guess: some three pounds a head in all, the rest with merchants, masters and banks";
    /// Weeks of food in the house on the first day, on the middle.
    FIRST_FOOD_WEEKS = 16.0, "weeks", Chosen, "a guess: until the markets have found their feet, and for a first winter on new land";
    /// How much fuller or emptier than that one larder is than another.
    LARDERS_DIFFER = 0.5, "share", Chosen, "a guess; if all were alike, everybody would come back to market in the same week";
    /// Of those who live from the land, the ones who have ground enough to live from.
    FIRST_FARMERS = 0.35, "share", Read, "the middle of readings from England, Saxony, Artois and Sweden that lie between 10 and 80 in a hundred (comparison/reading/holdings.md)";
    /// Landlords and those who live like them.
    FIRST_OWNERS = 0.025, "share", Unchecked, "from memory of King's and Massie's tables: one family in thirty or forty";
    /// Degrees outside below which a home is heated.
    WARM_FROM = 18.0, "degrees", Unchecked, "from memory: the usual base of heating days";
    /// Mean degrees below that in the cool country for which the wants were written.
    USUAL_COLD = 8.3, "degrees", Unchecked, "from memory: some 3,000 heating degree days in northern England";

    // Getting about. How many hours it takes, how fast feet are and what an hour is worth: `cost`.
    /// How much longer a way through streets is than a straight line.
    STREETS_WIND = 1.25, "ratio", WorkedOut, "a net of square streets makes a way 1.27 times as long in the mean of all directions (4 over pi)";
    /// Ways to the shops in a year, there and back, for each who lives in a town.
    SHOPS_A_YEAR = 87.0, "journeys a head a year", ReadBefore, "174 journeys to shops, each way counted by itself, England 2014 (National Travel Survey, in comparison/reading/ways.md)";
    /// Days of school in a year, and how far the nearest school is where no town is.
    SCHOOL_DAYS = 190.0, "days", Unchecked, "as in England today, from memory";
    VILLAGE_SCHOOL_KM = 1.0, "km", Chosen, "a guess: in the same village or the next";
}

/// How well the grown people of an old country know their trade on the first day.
pub(crate) const FIRST_SKILL: f32 = 0.9;
