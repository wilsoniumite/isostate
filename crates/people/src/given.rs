//! What is given about people and does not come out: how long a body lives, what an hour of
//! rest is worth, how far ahead a family looks. What they do with it comes out.
//!
//! What others have to know as well stands once, in `cost`: how patient people are
//! (`cost::WAITING`), how long they work in a year
//! (`cost::year`), and what the first of them were paid (`cost::given::FIRST_WAGE`).
//!
//! Nothing here has been fitted to a run. A number marked `Chosen` is a guess that says so.

pub use cost::given::{INTO_ONE, RECKONS_DAYS};

base::givens! { pub GIVENS:
    /// Of what a family earns until pay day or the harvest, the part for which shops let it have bread, fuel and shoes before.
    ON_THE_SLATE = 0.5, "share", Chosen, "a guess: the rest is rent, and what has to be bought where nobody chalks up anything";
    // Days of their own
    /// Days between two counts of a group's people.
    COUNTS_DAYS = 56.0, "days", Chosen, "short beside the years over which ages and families change";
    /// Days between two looks at other towns.
    LOOKS_ROUND_DAYS = 182.0, "days", Chosen, "a guess: twice a year";
    /// Days between two times that a group thinks about schools, trades and what it leaves.
    THINKS_DAYS = 365.0, "days", Chosen, "design page 2: large decisions about once a year";
    /// People of one trade in one town, whatever their age, who have one purse between them. More than that have one for each ten years of birth.
    OWN_PURSE = 400.0, "people", Chosen, "some eighty homes: with 300 a third of all groups went and 4 in 100 people were told more coarsely, with 1,000 half and 14 in 100";
    /// Grown people below which a group moves in with the next.
    FEW = 9.0, "people", Chosen, "half a dozen homes; smaller groups cost as much to reckon and say nothing";
    /// The same among those who live from a firm or an estate: three such homes are worth telling apart.
    FEW_OWNERS = 3.0, "people", Chosen, "a guess: two homes";

    // The purse
    /// Years of income a group with plenty would like to have put by when it is sixty.
    SAVES_YEARS = 3.0, "years", Chosen, "a guess; what it can spare decides how much of it comes about";
    /// How far apart lies what the homes of one group have put by: the logarithm by which two in three of them are off the middle one.
    HOMES_DIFFER = 0.9, "log", Chosen, "a guess: with it the home at the tenth place of a hundred has ten times as much as the one at the ninetieth. All homes of England together lay much further apart, but one group is of one trade and age";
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
    /// What lasts so long is worth a journey to another town.
    BOUGHT_SELDOM = 1.0, "years", Chosen, "design page 14: what is bought once a year, or once in a life";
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
    /// Nobody at a stall weighs out less of what is sold by weight.
    LEAST_WEIGHED_T = 0.00045, "tonnes", Chosen, "a pound of 0.4536 kg; spices and tea went by the ounce, so of what goes so far a week's worth for one head is enough";
    /// Goods half spoiled within so many days are eaten when they are bought.
    FRESH_DAYS = 10.0, "days", Chosen, "a week and a little over";
    /// Of a hunger people have heard from their parents before they live through one: once in so many years a harvest fails, for
    /// so many weeks there is too little, and bread costs so many times the usual.
    HUNGER_EVERY = 6.0, "years", Unchecked, "from memory of W. G. Hoskins 1964 and 1968: of the English harvests between 1480 and 1759 one in four was poor and about one in six a dearth";
    HUNGER_WEEKS = 26.0, "weeks", Chosen, "a guess: a bad harvest gives out about the end of winter, and new corn is threshed in September";
    HUNGER_DEAR = 2.0, "ratio", Unchecked, "from memory: wheat in 1740 and in 1766 cost half as much again to twice the usual; Davenant has it at two and a half times when three tenths are missing";
    /// Years for which a family goes by what it has run short of.
    A_LIFE = 40.0, "years", Chosen, "Stella, 24 Dec 2026: whoever went hungry as a child remembers it for life; and a grown life is some forty years";
    /// So much of what parents ran short of their children have in mind who set up for themselves.
    TOLD_AT_HOME = 0.5, "share", Chosen, "a guess: the children were there for half of it, and heard of the rest";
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
    /// How unlike families are in what a room in the streets is worth to them beside one in a village: where one costs so much of a rent less than
    /// the other, nearly three times (e) as many take it.
    STREETS_OR_LANES = 0.2, "of the lesser rent", Chosen, "a guess: whoever has a garden, a brother or an alehouse in one of the two does not move for a shilling or two a year";
    /// What people give up of what they live on to live where fewer die: so many years of it for each death.
    DEATHS_SHUNNED = 5.0, "years of an income", Unchecked, "from memory: labourers in the towns of the north of England between 1834 and 1905 were paid some 3 to 7 in 100 more for all that was worse there (J. G. Williamson 1981, on urban disamenities), where about 10 in 1,000 more died each year than in the villages";
    /// For how many weeks somebody has had his work in the town, or out of it, before he takes a room there.
    MOVES_FOR_WORK_WEEKS = 13.0, "weeks", Chosen, "a guess: nobody gives up his room for the harvest or for one ship";
    /// Days before an agreement runs out that a family looks for the next.
    LOOKS_AHEAD_DAYS = 30.0, "days", Chosen, "a month's notice";
    /// People who can lie down in one room, and no more.
    LIE_IN_A_ROOM = 8.0, "heads", Unchecked, "from memory: seven and eight to a room were counted in the worst closes of Glasgow and Edinburgh in 1861 and in the one-room cabins of Ireland in 1841, seldom more";
    /// Up to so many to a room, others are taken in.
    TAKES_IN = 4.0, "heads", Chosen, "a guess: a family of five in a room and a half finds a corner for a cousin and not for a household";
    /// Weeks within which a family without a house means to have one.
    RAISES_WEEKS = 4.0, "weeks", Unchecked, "from memory: a first cabin stood three to six weeks after the first tree was felled";
    /// Of the hours that they could give to anything, those that go to it while they have no roof.
    ROOF_FIRST = 0.6, "share", Chosen, "a guess: the rest goes to what has to be sown and to the pot";
    /// Hours a year with which people keep up a house that they put up themselves, where nobody says it better.
    KEEPS_UP = 30.0, "hours", Unchecked, "from memory: some days of thatching and daubing before the winter";
    /// What a house of one's own is worth beyond the sum: nobody can put its people out in a bad year, nor tell
    /// them what to plant behind it. As a share of the rent.
    OWN_MASTER = 0.15, "share", Chosen, "a guess: rents were behind in one year of six or so, and whoever is put out loses about the rent of a year";
    /// What people would give for a room with boards, a pane and a chimney beside one of logs or clay with a hole
    /// for the smoke, as a part of the rent of the first.
    CABINS_ARE_WORSE = 0.4, "share", Chosen, "a guess: whoever could left the cabin within ten to twenty years";
    /// Years of bare living for which somebody in need borrows on his house.
    BORROWS_YEARS = 0.5, "years", Chosen, "a guess: until the next harvest";
    /// Months without a payment after which whoever lent on a house has it.
    HOUSE_WAITED_FOR = 12.0, "months", Chosen, "from memory: the day in the deed was half a year off, and the court gave the debtor another half year; then the lender had the whole house, whatever it was worth";
    /// Years over which the rest is paid off.
    PAID_OFF_YEARS = 14.0, "years", Unchecked, "from memory: the first building societies wound up when every member had his house, after some ten to fifteen years";
    /// Years that a tenant can count on ground that he has let to him.
    LEASE_LEFT = 6.0, "years", Chosen, "a guess: a sixth of the leases end in a year (LEASES_END in fields)";
    /// Of the homes that would be better off with a house of their own, those that come to it within a year.
    BUILDS_A_YEAR = 0.25, "share", Chosen, "a guess: it takes some years to have the coin, the weeks and the mind for it together";
    /// Warmer than this in the mean of a month nobody dies of sleeping in the open.
    NO_ROOF_FROM = 12.0, "°C", Chosen, "a guess: nights are some five degrees colder than the mean";
    /// And for every ten degrees below that: deaths in a year of those who are twenty-five.
    NO_ROOF_KILLS = 0.12, "a year", Unchecked, "from memory: of some 8,000 who wintered by the Missouri in 1846 in tents, wagons and dugouts one in ten to fifteen died in five months at five below freezing; the small and the old were most of them";
    /// How much oftener a fever strikes those who lie in the wet.
    WET_WEAKENS = 1.8, "ratio", Chosen, "a guess, from what is told of camps";
    /// Of those who came from elsewhere and have no roof when it freezes, how many go home within the year at that
    /// pace.
    WINTERS_AT_HOME = 4.0, "a year", Chosen, "a guess: most of them within a quarter";
    /// How strongly a town with empty rooms draws those who have no roof, as a gain in what they live on.
    A_ROOF_DRAWS = 1.5, "share", Chosen, "a guess: nobody winters in the open for the sake of a better wage";
    /// The part of its income that a family will not go beyond for rent.
    RENT_AT_MOST = 0.5, "share", Chosen, "a guess; the worth of a coin nearly always decides sooner";

    // Work
    /// What an hour of rest is worth where people work the year of 1750, in the units of worth of
    /// facts/people/wants.toml, to those of whom it was read. In the game it is told in the country's own measure (`Ctx::taste`),
    /// as is HOUSE_WEIGHT.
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
    /// How much less women are paid than the same hands would bring, for the places that are left to them, until the law asks for a man's pay for a man's work and a generation has passed.
    KEPT_DOWN = 0.25, "share", Chosen, "the other half of the same 0.60. Girls of the mills of 1833 earned what boys did until about sixteen, and women of thirty 0.43 of a man; the middle pay of all women stood at 0.51 of the men's in 1886, 0.47 in 1938 and 0.54 in 1970, and only then rose, to 0.81 in 2010 (the same page)";
    /// What somebody does who has only begun to learn a trade, beside one who knows it.
    LEARNER = 0.35, "share", Chosen, "a guess: learners were fed and paid little";
    /// Of those who are lacking in a trade that is learnt at school, the part that is taken on in a week as beginners.
    CALLED_A_WEEK = 0.25, "share", Chosen, "a guess: most of them within two months";
    /// Weeks without work in which two in three have given way as far as they will.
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
    HOUSE_ENOUGH = 13.0, "hours a day", WorkedOut, "with the two below it, from three readings of whole households: 5 hours about 1750, 7.5 about 1900 with a tap and a range, 7 in 2005 when machines did three sevenths of it (comparison/reading/spending.md, point 4)";
    /// How soon it is enough, as in facts/people/wants.toml.
    HOUSE_SATES = 0.8, "power", WorkedOut, "the same";
    /// What it weighs beside the wants there.
    HOUSE_WEIGHT = 0.245, "worth", WorkedOut, "the same, with an hour of hers worth 1.8 times REST in 1750, 0.8 in 1904 and 0.12 in 2002";
    /// What an hour of hers is worth on the first day, in hours of rest.
    HOUR_AT_FIRST = 1.8, "ratio", WorkedOut, "an hour's pay is worth three hours of rest to a labourer of 1750, and hers was 0.6 of that";
    /// Hours a day that a home of 1900 gave to what things and services have taken over since.
    HOUSE_BY_HAND = 7.5, "hours a day", Read, "54 hours a week of a man and a woman together in 1900 (Ramey and Francis 2009, table 4, in the same page); goods/house.toml says of each machine what it saves in such a home";
    /// Rooms of a house that takes so much, for all who live round one hearth. One with more takes more by its rooms, to those who live
    /// in it or to their servants.
    HOUSE_ROOMS = 4.7, "rooms", WorkedOut, "England and Wales 1911: of 100 families 3 had one room, 8 two, 14 three, 25 four, 21 five, 14 six and 15 seven and more, the kitchen counted, for 4.36 heads (census, general report, section 6, visionofbritain.org.uk; those with more taken as eight). It is the kind of house of which 7.5 hours about 1900 were read; at the nine rooms to ten people as which `towns` lays them out the 4.75 heads of 1750 have 4.3";
    /// And beside that for each child under six.
    CHILD_HOURS = 1.0, "hours", Chosen, "a guess: more for the first and less for the fourth; mothers of eleven western countries gave 54 minutes a day to the care of children in 1965 and 104 in 2012 (comparison/reading/children.md)";
    /// Days after the harvest by which a family has threshed and sold what pays for a loan on its field.
    THRESHES_DAYS = 90.0, "days", Chosen, "a guess: corn was threshed all through the winter, and rents were due at Christmas and Lady Day";
    /// Years over which people have come to know how much dearer or cheaper everything becomes.
    LOOKS_BACK = 15.0, "years", Chosen, "a guess: half a working life; prices of 1750 to 1900 went up and down by a third within twenty years, and who lent on consols asked three in a hundred all the same";
    /// The least that a partner puts into a firm before it is cut into shares.
    SHARE_LEAST = 5.0, "pounds of 1750", Chosen, "a guess: a share in a canal was a hundred pounds, one in a ship or a shop a few";
    /// The part of the people of ninety and more who cannot get through a day without somebody, none of whom is younger than
    /// seventy; and hours a day that such a one takes of whoever looks after him.
    FRAIL = 0.6, "share", Unchecked, "from memory of surveys of about 2000: one in ten from seventy to seventy-five, half and more past ninety";
    TENDED_HOURS = 3.0, "hours a day", Unchecked, "from memory: twenty hours a week and more, by those who look after a parent";
    /// The least that keeps a home going: fire, water and porridge.
    HOUSE_LEAST = 2.2, "hours a day", Chosen, "a guess: less than half of what a home of 1750 gave";
    /// The part of a child's strength that the house has of it while it is at school.
    PUPILS_HELP = 0.2, "share", Chosen, "a guess: before and after school";
    /// How much more than half of it falls to women who are not paid for any work.
    HOUSE_CUSTOM = 0.45, "share", WorkedOut, "0.93 of it was theirs in 1900 and 0.64 in 2005 (the same page), when they worked for pay a twentieth and some seven tenths of what men did";
    /// Units of a good table that a year of the best kept house adds for each grown person.
    HOT_DINNERS = 0.2, "units a year", Chosen, "a guess: as much as twenty kilograms of meat, for a stew instead of cold bread";
    /// The most of a want that is met by what comes for nothing. Whoever goes to church still goes to the fair, and buys half of what he would have.
    AT_MOST_FREE = 0.5, "share", Chosen, "a guess: people want a change";
    /// The least part of its price that somebody pays for the sake of the want for which he buys a thing, however much it is worth for others besides.
    NEXT_TO_NOTHING = 0.05, "share", Chosen, "a guess: bacon that fills for less than bread is not liked for nothing, or people would eat it alone";
    /// Days in which somebody who has just sat down in a place has had nothing yet that he could count on.
    SITS_DOWN_DAYS = 60.0, "days", Chosen, "a guess: as many market days as it takes to have everything in the house once";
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
    /// The part of its income that a rich house gives for study: a scholar in the house, a laboratory.
    PATRONS_GIVE = 0.02, "share", Chosen, "a guess: a landlord of 2,000 pounds a year paid a tutor or a librarian 30 to 60 (from memory)";
    /// Of the day of one servant, so much has to be wanted and paid for before a household takes on any.
    TAKES_ON = 0.5, "share", Chosen, "a guess: two houses may share a girl";

    // At one's own bench
    /// What an hour at home is reckoned at beside a labourer's hour for hire.
    HOME_HOUR = 0.6, "ratio", Chosen, "a guess: hours between meals, in one's own house";
    /// Weeks between two looks at other work for the bench.
    BENCH_WEEKS = 13.0, "weeks", Chosen, "a guess: a few times a year";
    /// Of those of a group who sit at one bench and hear of something better, the part that goes there at once.
    LEAVE_A_BENCH = 0.25, "share", Chosen, "a guess: neighbours follow each other within a year or two and not in a week";
    /// How often somebody who looks for work for the bench tries a thing nobody here sells.
    TRIES = 0.06, "share", Chosen, "a guess: some town tries most things within a few years";
    /// The part of the spare hours that goes into a first lot.
    FIRST_LOT = 0.25, "share", Chosen, "a guess: nobody makes a year's stock of what may not sell";

    // Free land
    /// Standing timber on a hectare that is woods from side to side.
    THICK_WOOD = 200.0, "m3/ha", Unchecked, "a grown natural wood has 200 to 400";
    /// What such ground bears beside the fields of the same tract, which were taken first.
    LEFT_OVER = 0.7, "share", Chosen, "a guess: the best ground goes first";
    /// How much more readily people marry, and how many more children they would like, where free land offers a place.
    LAND_CALLS = 0.35, "share", ReadBefore, "before births fell about four children to a woman lived to grow up in the countries of settlers, against three in Europe (J. J. Sánchez-Barricarte 2018, p. 56): four over three, less what they lived better";

    // Ground of one's own
    /// Weeks of idle hands after which a family looks for ground to clear.
    LOOKS_FOR_GROUND = 6.0, "weeks", Chosen, "a guess: it is no light thing to go";
    /// Years for which somebody has to have food who goes out to clear ground.
    FED_UNTIL = 0.5, "years", Read, "first returns came after 6 to 18 months (comparison/reading/holdings.md); the shorter, since they go while they can still get back";
    /// Hectares of a holding that a home can live from. For the beasts and the seed of so many somebody has to have the coin who begins on one, and with less than half of it a family
    /// that lives from the land looks for more as soon as it can.
    FARM_HA = 5.0, "ha", Read, "what a home of farmers has here on the first day (design page 14); 6 in England and 16 in New England were enough to live from (comparison/reading/holdings.md)";
    /// Days from the first ripe field until there is new flour in the house.
    NEW_CORN_DAYS = 30.0, "days", Unchecked, "three weeks of reaping, and the first sheaves threshed for the mill";
    /// What a family eats that has enough of its own in the barn, beside the least.
    EATS_ITS_FILL = 1.3, "ratio", Chosen, "a guess: some 2,700 kilocalories a day, about what farm people of the time are said to have eaten";
    /// Food is worth drying or smoking if it keeps so many times as long afterwards.
    KEEPS_LONGER = 4.0, "times", Chosen, "a guess: nobody dries an apple in October to have it until Christmas";
    /// What is less than this part of all that goes into it nobody weighs in a kitchen: there is less salt in the cheese than there ought to be.
    A_PINCH = 0.05, "of the weight", Chosen, "a guess: salt in cheese and bread, and not the salt of a ham";
    /// And so much of it is left then that does not go bad.
    UNSALTED = 0.85, "share", Chosen, "a guess, the same as on the farms (`fields::dairy`)";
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
    /// Of the students who have too little to eat where they study, the part that goes home to eat in a week.
    HOME_TO_EAT = 0.25, "share", Chosen, "a guess: most of them within two months, for he writes first and waits for what comes";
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
    /// The part of their own years at school that parents see to for their children, whatever it brings, where they
    /// cannot spare what as many would cost. The others give as much as they had.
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
    YOUNG_DIE = 0.095, "a year", WorkedOut, "with NEWBORN_DIE and CROWDING_KILLS, fitted by hand to babies dead of 1,000 born in England before 1750: under 100 in the remotest parishes, 209 to 270 in market towns, 300 to 450 in London (R. Davenport 2020; comparison/reading/deaths.md)";
    /// Years in which that falls to about a third.
    YOUNG_FADES = 1.7, "years", Unchecked, "the same: most of those who died young died before they were five";
    /// How much sooner hunger kills a newborn than somebody of twenty-five. It falls evenly to 1 at twenty-two.
    WEAK = 2.4, "ratio", ReadBefore, "Sweden's hungry year 1773 beside 1766 to 1770: 29 more of 1,000 babies died, and 12 of those of twenty-five (Our World in Data from the Human Mortality Database)";
    /// How that grows with each year of age past twenty-five.
    WEAK_GROWS = 0.04, "a year", WorkedOut, "the same year: 23 more of 1,000 at forty-five, 56 at sixty-five and 109 at eighty; this gives 27, 59 and 108";
    /// Newborn who die within a week, in the best conditions of 1750.
    NEWBORN_DIE = 0.033, "share", WorkedOut, "with YOUNG_DIE, from the same parishes";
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
    /// How much of that the grown feel, beside children.
    THIN_GROWN = 0.45, "share", Chosen, "a guess: they bear it better";
    /// How fast hunger itself, and what it does to a body, kills somebody of twenty-five who has nothing at all to eat.
    HUNGER_KILLS = 4.3, "a year", Unchecked, "half of what fits three hungers, with HUNGER_BITES: at half of the least two in three die within a year (a guess); in Ireland in 1847 some 4 or 5 in 100 died who had about 0.85 of it; in Sweden in 1773 12 more of 1,000 at twenty-five with about 0.9 (what was eaten is from memory). The other half die of the fevers that hunger breeds: so it was in Ireland (J. Mokyr and C. Ó Gráda 1999, table 5; comparison/reading/deaths.md)";
    /// How that grows with what they lack: its power.
    HUNGER_BITES = 3.0, "power", Unchecked, "the same three hungers. It was 1.5, by which a tenth too little killed one in ten grown people in a year; bodies that are a little short burn less and hold out (36 men on 0.75 of the least for half a year, Minnesota 1944, from memory: none died)";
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
    /// How much likelier small children die in the most crowded streets with foul water, under the coal smoke of the 1850s, beside open country.
    CROWDING_KILLS = 2.0, "share", WorkedOut, "fitted to deaths by age in English districts of the 1860s: 1.4 in the larger towns, 1.8 in the densest, 2.3 in Manchester, 3.1 in Liverpool, some of it poverty (W. Farr 1885, p. 177; comparison/reading/deaths.md, which takes 1.5 to 3)";
    /// The part of that which comes of foul water, and goes when there are mains and drains.
    WATER_PART = 0.38, "share", WorkedOut, "clean water and sewers together took 23 in 100 of the deaths under five near Boston, 1880 to 1920 (M. Alsan and C. Goldin 2019), and some six in ten of a town child's deaths come of the town; of the extra deaths in dense English districts 36 in 100 were of the bowels (A. Hinde and B. Harris 2019)";
    /// The part of it that comes of coal smoke.
    SMOKE_PART = 0.33, "share", ReadBefore, "industrial coal did a third of the towns' extra deaths in England and Wales, 1851 to 1860 (B. Beach and W. W. Hanlon 2018, abstract)";
    /// Tonnes of raw coal burnt in a year on a square kilometre of a town's built ground at which smoke does half of the harm it can.
    SMOKE_USUAL = 40000.0, "t/km2 a year", Unchecked, "from memory: London about 1860 burnt some five million tonnes on some 120 square kilometres";
    /// People to a square kilometre of built ground at which half of that is felt.
    CROWDED = 12000.0, "people a km2", Unchecked, "from memory: a market town had some 10,000, the worst quarters 100,000";
    /// How much of that somebody meets who works on the land.
    COUNTRY_MEETS = 0.15, "share", Chosen, "a guess: on market days";
    /// What several to a room do beside what a crowded street does.
    ROOM_CROWDS = 0.5, "share", Chosen, "a guess, kept as it was. It is not small: children under five in one room died nearly four times as often as in four rooms, Dundee in the 1880s, part of it poverty (T. Carnelley and others 1887)";
    /// How much of the dangers of a town the grown feel beside children.
    GROWN_FEEL = 0.3, "share", WorkedOut, "0.2 to 0.35 in six groups of English districts of the 1860s, 0.1 in London (W. Farr 1885, p. 177)";
    /// How much of them the old feel, most of whose sicknesses are their own.
    OLD_FEEL = 0.4, "share", WorkedOut, "0.3 to 0.5 in the four densest groups of the same table";
    /// How much of that good comes of water that nobody filters.
    UNFILTERED = 0.4, "share", Chosen, "a guess: a main from up the river brings less than the pump beside the privy, and London had cholera from it all the same";
    /// The part of all deaths that a nurse and a doctor at hand prevent by what people of 1750 know, beside what stands with the ideas. Ideas raise it (`care.saves`).
    CARE_SAVES = 0.02, "share", Chosen, "next to nothing; a good hospital between the wars saved one in ten of the babies who would have died (A. Hollingsworth and others 2022), and the ideas bring it to that";
    // Work and tobacco
    /// Killed at work in a year, of a thousand at work, in trades that say nothing of their own.
    WORK_KILLS = 0.00026, "share a year", ReadBefore, "0.26 of 1,000 workers in Britain in 1900, all trades together (S. Roberts and others 2021)";
    /// How much likelier the grown and the old die who have smoked a kilogram a year each, a generation ago.
    TOBACCO_KILLS = 0.1, "for 1 kg a year", Unchecked, "19 in 100 deaths of men and 14 of women in England and Wales about 2008 were due to smoking (L. Stoeldraijer and others 2015); thirty years before they smoked some two kilograms each (from memory)";
    /// Years from smoking to dying of it.
    TOBACCO_YEARS = 30.0, "years", Unchecked, "from memory: deaths of the lungs followed cigarettes by some thirty years";
    /// How much of a pipe's smoke goes to the lungs, beside a cigarette's.
    PIPES_INHALED = 0.2, "share", Unchecked, "from memory: pipe smokers of 1950 who had never smoked cigarettes died hardly oftener than others";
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
    /// Births a year of a woman who lives with a man are spread over her age by a curve (`town::Ages`), which gives so many from twenty to forty-five.
    BORN_IN_MARRIAGE = 7.6, "children", ReadBefore, "born to a woman married from 20 to 44 in England, 17th century; France 9.0, Germany 8.1 (M. W. Flinn 1981 in G. Clark, table 3)";
    /// How soon the unmarried marry in the ordinary run of things, at the age at which most do.
    WEDS = 0.13, "a year", WorkedOut, "with the curve of ages: women then marry at 25.2 on the mean and 13.6 in 100 never do. England had 25.4 from 1700 to 1749, and 13.5 in 100 on the mean of all generations (E. A. Wrigley and R. S. Schofield 1983; A. Reid 2024). Half as easy again to set up a home, and it gives 23.9 years, 5 in 100, and 5.5 children to a woman where it was 4.6: about what England had in 1820";
    /// The same for a young widow.
    WEDS_AGAIN = 0.15, "a year", Unchecked, "from memory: about half of the widows under forty found another man within some five years, and few past fifty";
    /// The mean age at which women marry, where nobody has lately.
    WED_AT = 25.0, "years", ReadBefore, "25.4 from 1700 to 1749 and 24.0 from 1750 to 1799 in thirteen English parishes (E. A. Wrigley and R. S. Schofield 1983)";
    /// Births of a woman without a man, beside those of one of her age who has one.
    ALONE_BEARS = 0.05, "share", Unchecked, "from memory: some 5 in 100 births in England about 1800 were outside marriage";
    /// Mothers who die of a birth in 1750.
    CHILDBED = 0.012, "share", ReadBefore, "12 of 1,000 births in England before 1800, 5 in the 19th century and until about 1935 (Cambridge Group 2024)";
    /// How strongly children wait for better days in a year in which one lives worse than of late.
    YEAR_BENDS = 0.4, "power", ReadBefore, "births inside marriage followed the pay of that year so, England 1540 to 1850: 7 in 100 more for pay 17 in 100 higher (F. Cinnirella, M. Klemp and J. Weisdorf 2017; disputed, comparison/reading/children.md)";
    /// Years over which people forget how they lived before.
    USUAL_YEARS = 3.0, "years", Chosen, "a guess";
    /// Years in which two in three of the children come that a hungry or a bad year has put off.
    BACK_YEARS = 0.7, "years", WorkedOut, "births in the starved cities of the Netherlands stood at 162 in 100 of before in the year after the hunger and at 121 where nobody had starved: more came back than were lost (comparison/reading/children.md)";
    /// Years after which such a child is not wanted or not possible any more.
    TOO_LATE_YEARS = 10.0, "years", Chosen, "a guess: half of a bearing life";
    /// Of the couples of a town that has just heard of it, those who plan their family.
    FIRST_PLANNERS = 0.02, "share", Chosen, "a guess";
    /// How fast planning goes from couple to couple where nobody wants another child. Where people want as many as come it does not spread.
    PLANS_SPREAD = 0.12, "a year", WorkedOut, "about one couple in seven planned in England in 1900, two in five in 1930 and all of them in 2000 (by the hand sum of comparison/reading/children.md), which is 0.05 a year where some 0.4 of the children were not wanted";
    /// Children a couple would like to see grow up, if they cost nothing and life were as it was.
    CHILDREN_WISHED = 4.2, "children", Chosen, "a guess at human nature; what each costs takes most of it away";
    /// What a child may cost of a couple's income before the wish falls to about a third.
    CHILD_WEIGHS = 0.42, "share", Chosen, "a guess; American laws and Prussian schools say births answer more strongly (comparison/reading/children.md)";
    /// What a child cost a couple of 1750 over the years beside what they had, where it worked from nine on:
    /// for the years before a game that opens later (`cohorts`).
    COST_IN_1750 = 0.17, "share", WorkedOut, "what `couples::child_costs` comes to in the first quarter of a game: 0.08 for those with ground of their own to 0.27 for those who rent in a town";
    /// What a child has of the living of a grown person in its home, food, clothes and all, without its bed and its school.
    CHILD_LIVES = 0.48, "share", WorkedOut, "0.8 of what it eats beside a grown person, which is 0.6: from the 0.64 to 0.70 of American families of 2015, less their part of the home, school and care (USDA 2017; comparison/reading/children.md). It was counted twice, once here and once as a smaller mouth";
    /// The part of a room that it takes beside what one of the wants counts for a child.
    CHILD_ROOM = 0.5, "share", Chosen, "a guess: children share beds";
    /// What a child takes of its mother's pay over the years in which it grows up, where she works for hire away from the house and the field. There it is beside her.
    CHILD_HOLDS = 0.1, "share", WorkedOut, "a third of her work lost in Britain today for two children through half of a working life is a twelfth for each, and it was more about 1960 (H. Kleven and others 2024); on farms next to nothing before 1911";
    /// How many fewer children people would like where nobody finds work.
    IDLE_WEIGHS = 0.8, "share", ReadBefore, "each point of unemployment took 0.8 in 100 off the births of that year, United States 1975 to 2010 (J. Currie and H. Schwandt 2015)";
    /// Food beside the least from which as many children are conceived as ever. With half of that it is half as many, and with nothing none.
    FERTILE = 0.9, "ratio", WorkedOut, "the starved cities of the Netherlands had under 0.4 to about 0.55 of the least in the winter of 1944 and conceived 56 in 100 of before; at 0.88 before that winter births had not fallen (comparison/reading/children.md)";
    /// How much the wish for children, and the readiness to marry, follow from living better or worse than as a child.
    HOPE_BENDS = 0.5, "power", ReadBefore, "Stella, 19 Dec 2026: births follow the feeling of opportunity. The American coal towns of the 1970s give 0.5 (D. Black and others, in Currie and Schwandt 2015); of 44 studies of living beside one's youth 30 found it at work (D. Macunovich 1998)";
    /// Years over which parents come to see that children live.
    GENERATION = 18.0, "years", ReadBefore, "births inside marriage fell 18.5 years after deaths of the young, on the mean of the countries with both dates (J. J. Sánchez-Barricarte 2018, table 2)";
    /// The part of the children that parents of 1750 expect to live.
    LIVED_BEFORE = 0.62, "share", Unchecked, "from memory of English parish registers";
    /// The part of a man's pay for which a girl goes into service, bed and board counted.
    IN_SERVICE = 0.8, "share", Chosen, "a guess: girls left home before boys did, though they were paid half as much";
    /// How readily somebody of twenty leaves home to live by his own work, where that would just feed and house him: half as readily as where it would do so many times over.
    LEAVES_HOME = 0.5, "a year", WorkedOut, "with its curve of ages and those who leave to marry, people then leave at 19.1 on the mean; men did at 19.2 and women at 17.8 in England in 1851 (J. Day 2020, table 2)";
    /// What somebody alone wants to live on, beside the least. How well a couple wants to live is no given: they go by the homes round them (`couples::ordinary`).
    PLAIN_LIVING = 1.3, "ratio", Chosen, "a guess";
    /// The part of its share of the family's coin that a child takes along.
    DOWRY = 0.5, "share", Chosen, "a guess";

    // Fevers
    /// Fevers that begin in a year among ten thousand people who live crowded with foul water.
    FEVERS = 0.12, "a year", Chosen, "a guess: one in a generation in a market town, by itself";
    /// Fevers of hunger that begin in a year among a thousand people who starve, in a town or out in its country.
    HUNGER_BREEDS = 1.0, "a year", Chosen, "a guess: hardly a district of Ireland that starved was spared";
    /// How much faster it goes from town to town where everybody starves, for people wander.
    HUNGER_SPREADS = 10.0, "ratio", Chosen, "a guess";
    /// The part of a town that starves at which such a fever does not burn out.
    HUNGER_HOLDS = 0.5, "share", Chosen, "a guess: it ended in Ireland when the hunger did";
    /// How hard such a fever strikes somebody who is fed, beside a fever that strikes all alike.
    FED_FALL_ILL = 0.25, "share", Chosen, "a guess: doctors and priests died of it too, but few";
    /// How much harder it strikes somebody with nothing to eat than somebody who is fed.
    HUNGER_WEAKENS = 5.0, "ratio", WorkedOut, "so that somebody who lacks a seventh of what he needs dies of the fever as readily as of the hunger: in Ireland about half of the dead died of such fevers (J. Mokyr and C. Ó Gráda 1999, table 5)";
    /// How likely one who comes on the road out of a town full of such a fever brings it along.
    CARRY_IT = 0.05, "share", Chosen, "a guess: lice in one coat of twenty";
    /// Of those who come from beyond the sea, the ones who have not met what goes about here.
    FRESH_BY_SEA = 0.5, "share", Chosen, "a guess: half of them are from villages";
    /// Years in which two in three of those who come from the country have met what goes about in a town.
    SEASONING_YEARS = 5.0, "years", Chosen, "a guess: a fifth of London's dead of smallpox were young grown people from the country until about 1770 (comparison/reading/deaths.md)";
    /// How likely a fever is to reach a town next door in a week.
    FEVER_TRAVELS = 0.35, "a week", Chosen, "a guess";
    /// How much likelier people die while the worst of it lasts.
    FEVER_KILLS = 2.5, "share", Chosen, "a guess: a bad year then has half as many deaths again";
    /// The part of a town that goes hungry before it is told as news.
    HUNGER_TOLD = 0.08, "share", Chosen, "a guess";
    /// Weeks for which all the food in a town and on its land would last, below which it is told that there is none, and
    /// not that it is dear.
    STORES_BARE = 6.0, "weeks", Chosen, "a guess: about as long as it takes until carts come from further away, or until the first corn is ripe";

    // Moving
    /// What a man reckons to earn in a strange town at what anybody can do, beside its pay, where his trade has no place.
    STRANGE_WORK = 0.9, "share", Chosen, "a guess";
    /// The part of a year for pay that a couple reckons for her when it thinks of moving.
    HER_PART = 0.4, "share", Chosen, "a guess: a child or two";
    /// Grown people's worth of food, fuel and clothes in such a home.
    HOME_EATS = 3.0, "people", Chosen, "a guess: two grown and a child or two";
    /// Rooms of such a home.
    HOME_ROOMS = 1.5, "rooms", Chosen, "a guess";
    /// How far people err about a town they have only heard of, beside that the news is old.
    HEARSAY = 0.1, "share", Chosen, "a guess";
    /// Hours on foot that somebody who goes to another town for work weighs beside those of the way itself.
    HEARD_HOURS = 6.0, "hours", Chosen, "a guess: a day on foot";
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
    /// The part of the young who go in a year to a town they know where they would live twice as well, when they have a home of their own already.
    MOVES = 0.05, "a year", WorkedOut, "half of the 0.10 that gives England's flow of 0.8 in 100 of everybody a year between counties at a gain of a third (J. Long and J. Ferrie 2002; G. Boyer and T. Hatton 1997; comparison/reading/moving.md). The other half goes on the day they leave home";
    /// The part of those who leave home that goes there on that day, by the same sum.
    SETS_OUT = 0.75, "share", WorkedOut, "0.05 a year over the fifteen years from twenty to thirty-five: most people moved once, on leaving home (J. Day 2020)";
    /// Of those who came from elsewhere, the part that goes home again in a year, for no gain.
    TURNS_BACK = 0.025, "a year", WorkedOut, "about half of the later moves of American women went home (J. Kennan and J. Walker 2010), and every stream had a counter-stream: with three in ten from elsewhere this is 0.75 in 100 of everybody, where the page guesses 0.5";
    /// The part of the young who sail in a year where they have half of what one could still hope with, of those who can pay.
    HUNGRY_LEAVE = 0.07, "a year", WorkedOut, "Ireland at its worst lost 3 to 4 in 100 of everybody in a year (comparison/reading/moving.md)";
    /// The part of the young who cannot pay and take to the roads in a year where they have half of what a body needs.
    TAKE_THE_ROAD = 0.2, "a year", Unchecked, "100,000 were on the roads in the Finnish famine of the 1860s (M. Voutilainen 2016, p. 183), which is one in eighteen of all Finns; with some four in ten of them hungry, at about 0.6 of what a body needs (both from memory), that is this";
    /// Months of a labourer's living that the cheapest passage over the sea costs.
    PASSAGE_MONTHS = 5.0, "months", ReadBefore, "4 to 6 months of an unskilled man's pay from Ireland in the 1840s (C. Ó Gráda and K. O'Rourke 1997, p. 4)";
    /// Weeks without work after which somebody looks for some in another town.
    IDLE_BEFORE_AWAY = 2.0, "weeks", Chosen, "a guess: for less nobody packs his bag";
    /// Of the hands of a household kind that stands idle, the part that would go away for a season.
    GOES_AWAY = 0.34, "share", ReadBefore, "34 in 100 households of Rangpur in Bangladesh sent somebody away to work in the hungry months of 2008 (A. M. Mobarak and others 2011)";
    /// The part of a wage away from home that people give up to stay.
    WORTH_OF_HOME = 0.35, "share", ReadBefore, "35 in 100 of the pay, western India, 2009 to 2010 (C. Imbert and J. Papp 2020)";
    /// Hours on the road beyond which nobody goes for a season.
    WALKS_TO_WORK = 40.0, "hours", Chosen, "a guess: four or five days on foot";
    /// Hungry people who come to a town on foot within a month, beside those who live there, from which it is news.
    ROAD_TOLD = 0.002, "share", Chosen, "a guess: one for every hundred homes";
    /// Hours on the road beyond which nobody walks for bread.
    WALKS_FOR = 80.0, "hours", Chosen, "a guess: a week or two on foot";
    /// Of those who sailed and have not grown roots there, the part that comes home in a year.
    SEA_BACK = 0.05, "a year", WorkedOut, "with SEA_ROOTS: 42 in 100 of those who left the United Kingdom from 1871 to 1913 came back (T. Hatton 2019, p. 8)";
    /// Years in which two in three of them have grown roots there, or died.
    SEA_ROOTS = 14.0, "years", WorkedOut, "the same: 0.05 / (0.05 + 1/14) is 0.41";
    /// How readily people go where they know nobody, beside where many of theirs live.
    STRANGER = 0.35, "share", Chosen, "a guess, kept by comparison/reading/moving.md";
    /// People from home in a town, beside all at home, from which it is no stranger than a town can be. A quarter of that is half as good.
    KIN_ENOUGH = 0.05, "share", Chosen, "a guess. That it goes by the root is read: four times the people from home brought twice the migrants to six English regions, 1861 to 1901 (G. Boyer and T. Hatton 1997, p. 17)";
    /// Years for which the children of those who went still count as kin at home.
    KIN_YEARS = 30.0, "years", Chosen, "a guess: a generation";
    /// Weeks of living that it takes to settle in a new place.
    SETTLING_WEEKS = 10.0, "weeks", Chosen, "a guess";
    /// Bare livings of 1750 that people have in the country beyond the sea in that year.
    SEA_LIFE = 1.6, "ratio", Chosen, "a guess at a labourer's family in Europe";
    /// How that grows by the year.
    SEA_GROWS = 0.007, "a year", Unchecked, "from memory: real wages in Europe rose some eightfold in three hundred years; the world outside goes its own way";
    /// Settlers a year that a port draws where nobody has gone before.
    SEA_FEW = 150.0, "people a year", Chosen, "a guess: a ship";
    /// Settlers a year for each who came before.
    SEA_KIN = 0.08, "a year", ReadBefore, "a thousand Britons abroad drew 30 to 33 more in the next year and a thousand Irish 41, 1872 to 1913 (T. Hatton 2019, table 1); the rule multiplies this by something under one";
    /// Years for which news of hunger keeps settlers away.
    NEWS_YEARS = 3.0, "years", Chosen, "design page 9: some years";
    /// Months of a plain living that settlers bring in coin.
    SETTLER_MONTHS = 4.0, "months", Chosen, "a guess; goods they may not bring";

    /// The part of the settlers from beyond the sea who are grown.
    SETTLERS_GROWN = 0.75, "share", Chosen, "a guess: young couples with a child";
    /// Of the women among them, those who have a man, or find one on the quay.
    SETTLERS_WED = 0.9, "share", Chosen, "a guess: most of the men come alone";
    /// How well settlers know the work they come for.
    SETTLERS_KNOW = 0.7, "share", Chosen, "a guess";

    // The first day
    /// Pounds of coin a head in the purses of households.
    FIRST_COIN = 1.1, "pounds", Chosen, "a guess: some three pounds a head in all, the rest with merchants, masters and banks";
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
